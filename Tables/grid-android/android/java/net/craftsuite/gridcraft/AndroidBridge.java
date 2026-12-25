package net.craftsuite.gridcraft;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.FrameLayout;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * Native-side Android services for the Rustina Tables core. All methods are
 * static, fire-and-forget friendly (results are polled, never callbacks), so
 * the Rust side needs no activity-result plumbing.
 */
public class AndroidBridge {
    private static Activity activity;
    private static EditText edit;
    private static String mirror = "";
    private static boolean done = false;
    private static boolean suppressTextWatcher = false;

    // ---- lifecycle -------------------------------------------------------

    public static void ensure(Activity act) {
        activity = act;
        act.runOnUiThread(() -> {
            if (edit != null) return;
            edit = new EditText(act);
            edit.setLayoutParams(new FrameLayout.LayoutParams(1, 1));
            edit.setAlpha(0.0f);
            edit.setCursorVisible(false);
            edit.setBackground(null);
            edit.setSingleLine(false);
            edit.setMaxLines(6);
            edit.setImeOptions(EditorInfo.IME_ACTION_DONE
                    | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN);
            edit.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE);
            edit.setVisibility(View.GONE);
            edit.setFocusable(false);
            // The user dismissing the keyboard (Back) must be reported too: without this the Rust
            // side still sees an active IME and re-opens the keyboard on the next frame.
            edit.setOnKeyListener((v, keyCode, event) -> {
                if (keyCode == KeyEvent.KEYCODE_BACK && event.getAction() == KeyEvent.ACTION_UP) {
                    done = true;
                    return true;
                }
                return false;
            });
            edit.setOnEditorActionListener((v, actionId, event) -> {
                if (actionId == EditorInfo.IME_ACTION_DONE) {
                    done = true;
                    return true;
                }
                return false;
            });
            edit.addTextChangedListener(new TextWatcher() {
                public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
                public void onTextChanged(CharSequence s, int a, int b, int c) {}
                public void afterTextChanged(Editable s) {
                    if (!suppressTextWatcher) {
                        mirror = s.toString();
                    }
                }
            });
            ((ViewGroup) act.getWindow().getDecorView()).addView(edit);
        });
    }

    // ---- IME overlay ------------------------------------------------------

    public static void imeFocus(String text) {
        if (activity == null || edit == null) return;
        done = false;
        final String seed = text == null ? "" : text;
        mirror = seed;
        activity.runOnUiThread(() -> {
            suppressTextWatcher = true;
            try {
                edit.setVisibility(View.VISIBLE);
                edit.setText(seed);
                edit.setSelection(edit.getText().length());
            } finally {
                suppressTextWatcher = false;
            }
            edit.setFocusable(true);
            edit.setFocusableInTouchMode(true);
            edit.setShowSoftInputOnFocus(true);
            edit.requestFocusFromTouch();
            edit.postDelayed(
                    () -> {
                        if (edit.getVisibility() != View.VISIBLE) return;
                        InputMethodManager imm2 =
                                (InputMethodManager) activity.getSystemService(Context.INPUT_METHOD_SERVICE);
                        if (imm2 != null) {
                            imm2.showSoftInput(edit, InputMethodManager.SHOW_IMPLICIT);
                        }
                    },
                    100);
        });
    }

    /** Sync Rust-side text mutations back into the hidden EditText without losing focus. */
    public static void imeSetText(String text) {
        if (activity == null || edit == null) return;
        final String next = text == null ? "" : text;
        mirror = next;
        activity.runOnUiThread(() -> {
            if (!edit.getText().toString().equals(next)) {
                suppressTextWatcher = true;
                try {
                    edit.setText(next);
                    edit.setSelection(edit.getText().length());
                } finally {
                    suppressTextWatcher = false;
                }
            }
        });
    }

    /** Re-request the keyboard while the overlay owns the session. */
    public static void imeShow() {
        if (activity == null || edit == null) return;
        activity.runOnUiThread(() -> {
            try {
                if (edit.getVisibility() != View.VISIBLE) return;
                InputMethodManager imm =
                        (InputMethodManager) activity.getSystemService(Context.INPUT_METHOD_SERVICE);
                if (imm != null) {
                    imm.showSoftInput(edit, InputMethodManager.SHOW_IMPLICIT);
                }
            } catch (Exception ignored) {
            }
        });
    }

    /** Current overlay text (updated on the UI thread by the TextWatcher). */
    public static String imePoll() { return mirror == null ? "" : mirror; }

    public static boolean imeTakeDone() {
        boolean d = done;
        done = false;
        return d;
    }

    public static void imeHide() {
        if (activity == null || edit == null) return;
        activity.runOnUiThread(() -> {
            InputMethodManager imm =
                    (InputMethodManager) activity.getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm != null) {
                imm.hideSoftInputFromWindow(edit.getWindowToken(), 0);
            }
            edit.clearFocus();
            edit.setFocusable(false);
            edit.setVisibility(View.GONE);
        });
    }

    // ---- clipboard --------------------------------------------------------

    public static void putText(String s) {
        if (activity == null) return;
        final String text = s == null ? "" : s;
        activity.runOnUiThread(() -> {
            try {
                ClipboardManager cm =
                        (ClipboardManager) activity.getSystemService(Context.CLIPBOARD_SERVICE);
                if (cm != null) {
                    cm.setPrimaryClip(ClipData.newPlainText("Rustina Tables", text));
                }
            } catch (Exception ignored) {
            }
        });
    }

    public static String getText() {
        try {
            if (activity == null) return null;
            ClipboardManager cm =
                    (ClipboardManager) activity.getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm == null || !cm.hasPrimaryClip()) return null;
            CharSequence t = cm.getPrimaryClip().getItemAt(0).coerceToText(activity);
            return t == null ? null : t.toString();
        } catch (Exception e) {
            return null;
        }
    }

    // ---- system bars: solid + contrasting icons, never hidden --------------

    public static void styleBars(final boolean dark) {
        if (activity == null) return;
        activity.runOnUiThread(() -> {
            try {
                android.view.Window w = activity.getWindow();
                int bar = dark ? 0xFF000000 : 0xFFFFFFFF;
                w.setStatusBarColor(bar);
                w.setNavigationBarColor(bar);
                if (android.os.Build.VERSION.SDK_INT >= 30) {
                    android.view.WindowInsetsController c = w.getInsetsController();
                    if (c != null) {
                        int mask = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                                | android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                        c.setSystemBarsAppearance(dark ? 0 : mask, mask);
                    }
                } else {
                    android.view.View decor = w.getDecorView();
                    int vis = decor.getSystemUiVisibility();
                    int flags = android.view.View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                    if (android.os.Build.VERSION.SDK_INT >= 26) {
                        flags |= android.view.View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                    }
                    if (dark) vis &= ~flags;
                    else vis |= flags;
                    decor.setSystemUiVisibility(vis);
                }
            } catch (Exception ignored) {
            }
        });
    }

    /**
     * Live insets in dp as "left,top,right,bottom,imeBottom", or null before attach.
     * Supports both API 30+ WindowInsets.Type and API 24-29 legacy systemWindowInsets.
     */
    @SuppressWarnings("deprecation")
    public static String systemInsetsDp() {
        try {
            if (activity == null) return null;
            android.view.View decor = activity.getWindow().getDecorView();
            android.view.WindowInsets insets = decor.getRootWindowInsets();
            if (insets == null) return null;
            float density = activity.getResources().getDisplayMetrics().density;
            if (density <= 0) return null;
            int left = 0, top = 0, right = 0, bottom = 0, imeBottom = 0;
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets sys = insets.getInsetsIgnoringVisibility(
                        android.view.WindowInsets.Type.systemBars()
                                | android.view.WindowInsets.Type.displayCutout());
                android.graphics.Insets ime = insets.getInsets(android.view.WindowInsets.Type.ime());
                left = sys.left;
                top = sys.top;
                right = sys.right;
                bottom = sys.bottom;
                imeBottom = Math.max(0, ime.bottom - sys.bottom);
            } else {
                left = insets.getSystemWindowInsetLeft();
                top = insets.getSystemWindowInsetTop();
                right = insets.getSystemWindowInsetRight();
                bottom = insets.getSystemWindowInsetBottom();
            }
            return (left / density) + "," + (top / density) + "," + (right / density)
                    + "," + (bottom / density) + "," + (imeBottom / density);
        } catch (Exception e) {
            return null;
        }
    }

    // ---- system file picker (SAF via transparent helper activity) ---------

    public static void launchOpen(final String mimesCsv) {
        if (activity == null) return;
        activity.runOnUiThread(() -> {
            Intent i = new Intent(activity, FilePickerActivity.class);
            i.putExtra("mode", "open");
            i.putExtra("mimes", mimesCsv == null ? "" : mimesCsv);
            try {
                activity.startActivity(i);
            } catch (Exception ignored) {
            }
        });
    }

    public static void launchCreate(final String mime, final String title) {
        if (activity == null) return;
        activity.runOnUiThread(() -> {
            Intent i = new Intent(activity, FilePickerActivity.class);
            i.putExtra("mode", "create");
            i.putExtra("mime", mime == null ? "*/*" : mime);
            i.putExtra("title", title == null ? "" : title);
            try {
                activity.startActivity(i);
            } catch (Exception ignored) {
            }
        });
    }

    private static String openName;
    private static String openUri;
    private static byte[] openBytes;
    private static String createUri;
    private static boolean cancelled = false;

    private static String queryDisplayName(android.content.Context ctx, Uri uri) {
        try (Cursor c = ctx.getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return c.getString(idx);
            }
        } catch (Exception ignored) {
        }
        String last = uri.getLastPathSegment();
        return (last != null && !last.isEmpty()) ? last : "workbook";
    }

    private static byte[] readAllBytes(android.content.Context ctx, Uri uri) {
        try (InputStream in = ctx.getContentResolver().openInputStream(uri);
                ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            if (in == null) return null;
            byte[] buf = new byte[65536];
            int n;
            while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            return out.toByteArray();
        } catch (Exception e) {
            return null;
        }
    }

    /** Called by {@link FilePickerActivity} when an OPEN document returns. */
    public static synchronized void stashOpen(android.content.Context ctx, Uri uri) {
        openName = queryDisplayName(ctx, uri);
        openUri = uri.toString();
        openBytes = readAllBytes(ctx, uri);
        if (openBytes == null) {
            openName = null;
            openUri = null;
            cancelled = true;
            return;
        }
        cancelled = false;
    }

    /** Called by {@link FilePickerActivity} when a CREATE document returns. */
    public static synchronized void stashCreate(Uri uri) {
        createUri = uri == null ? null : uri.toString();
        cancelled = false;
    }

    public static synchronized void pickerCancelled() {
        cancelled = true;
    }

    public static synchronized String takeOpenName() {
        String n = openName;
        openName = null;
        return n;
    }

    public static synchronized String takeOpenUri() {
        String u = openUri;
        openUri = null;
        return u;
    }

    public static synchronized byte[] takeOpenBytes() {
        byte[] b = openBytes;
        openBytes = null;
        return b;
    }

    public static synchronized String takeCreateUri() {
        String u = createUri;
        createUri = null;
        return u;
    }

    public static synchronized boolean takeCancelled() {
        boolean c = cancelled;
        cancelled = false;
        return c;
    }

    public static boolean writeUri(String uri, byte[] data) {
        if (activity == null || uri == null || data == null) return false;
        Uri u = Uri.parse(uri);
        for (String mode : new String[] { "wt", "w" }) {
            try (OutputStream os = activity.getContentResolver().openOutputStream(u, mode)) {
                if (os != null) {
                    os.write(data);
                    os.flush();
                    return true;
                }
            } catch (Exception ignored) {
            }
        }
        return false;
    }

    // ---- inbound VIEW / SEND share ----------------------------------------

    private static Intent lastInboundIntent = null;
    private static String inboundName;
    private static String inboundUri;
    private static byte[] inboundBytes;

    public static String inboundName(Activity act) {
        readInbound(act);
        String n = inboundName;
        inboundName = null;
        return n;
    }

    public static String inboundUri(Activity act) {
        readInbound(act);
        String u = inboundUri;
        inboundUri = null;
        return u;
    }

    public static byte[] inboundBytes(Activity act) {
        readInbound(act);
        byte[] b = inboundBytes;
        inboundBytes = null;
        return b;
    }

    private static void readInbound(Activity act) {
        if (act == null) return;
        try {
            Intent intent = act.getIntent();
            if (intent == null || intent == lastInboundIntent) return;
            String action = intent.getAction();
            Uri uri = null;
            if (Intent.ACTION_VIEW.equals(action)) {
                uri = intent.getData();
            } else if (Intent.ACTION_SEND.equals(action)) {
                uri = intent.getParcelableExtra(Intent.EXTRA_STREAM);
            }
            if (uri == null) return;
            lastInboundIntent = intent;
            inboundName = queryDisplayName(act, uri);
            inboundUri = uri.toString();
            inboundBytes = readAllBytes(act, uri);
            if (inboundBytes == null) {
                inboundName = null;
                inboundUri = null;
            }
        } catch (Exception e) {
            inboundName = null;
            inboundUri = null;
            inboundBytes = null;
        }
    }
}
