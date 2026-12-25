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

    /** Backspaces pressed with nothing left in the box: they delete text only the app holds. */
    private static int deletes = 0;

    public static synchronized int imeTakeDeletes() {
        int n = deletes;
        deletes = 0;
        return n;
    }

    private static synchronized void addDeletes(int n) { deletes += n; }

    /** The hidden box the keyboard types into, reporting what a plain EditText keeps to itself. */
    private static final class ImeEdit extends EditText {
        ImeEdit(Context context) { super(context); }

        @Override
        public android.view.inputmethod.InputConnection onCreateInputConnection(EditorInfo info) {
            android.view.inputmethod.InputConnection base = super.onCreateInputConnection(info);
            if (base == null) return null;
            return new android.view.inputmethod.InputConnectionWrapper(base, true) {
                @Override
                public boolean deleteSurroundingText(int before, int after) {
                    if (before > 0 && length() == 0) addDeletes(before);
                    return super.deleteSurroundingText(before, after);
                }

                @Override
                public boolean sendKeyEvent(android.view.KeyEvent e) {
                    if (e.getAction() == android.view.KeyEvent.ACTION_DOWN
                            && e.getKeyCode() == android.view.KeyEvent.KEYCODE_DEL && length() == 0) {
                        addDeletes(1);
                    }
                    return super.sendKeyEvent(e);
                }
            };
        }

        /** Back reaches the box only here while the keyboard is up; it closes the keyboard. */
        @Override
        public boolean onKeyPreIme(int code, android.view.KeyEvent e) {
            if (code == android.view.KeyEvent.KEYCODE_BACK && e.getAction() == android.view.KeyEvent.ACTION_UP) {
                done = true;
            }
            return super.onKeyPreIme(code, e);
        }
    }

    // ---- lifecycle -------------------------------------------------------

    public static void ensure(Activity act) {
        activity = act;
        act.runOnUiThread(() -> {
            if (edit != null) return;
            edit = new ImeEdit(act);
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
        imeTakeDeletes();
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
                    // Not setText: that restarts the keyboard, which leaves its number page after every cell.
                    Editable now = edit.getText();
                    now.replace(0, now.length(), next);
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
            android.view.WindowInsets in = activity.getWindow().getDecorView().getRootWindowInsets();
            float d = activity.getResources().getDisplayMetrics().density;
            if (in == null || d <= 0) return null;
            int l, t, r, b, ime;
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets sys = in.getInsetsIgnoringVisibility(
                        android.view.WindowInsets.Type.systemBars()
                                | android.view.WindowInsets.Type.displayCutout());
                l = sys.left; t = sys.top; r = sys.right; b = sys.bottom;
                ime = in.getInsets(android.view.WindowInsets.Type.ime()).bottom - b;
            } else {
                // Stable insets are the bars alone, on whichever edge the rotation put them; the
                // system-window bottom also contains the keyboard.
                l = in.getStableInsetLeft(); t = in.getStableInsetTop();
                r = in.getStableInsetRight(); b = in.getStableInsetBottom();
                if (android.os.Build.VERSION.SDK_INT >= 28 && in.getDisplayCutout() != null) {
                    android.view.DisplayCutout c = in.getDisplayCutout();
                    l = Math.max(l, c.getSafeInsetLeft()); t = Math.max(t, c.getSafeInsetTop());
                    r = Math.max(r, c.getSafeInsetRight()); b = Math.max(b, c.getSafeInsetBottom());
                }
                ime = in.getSystemWindowInsetBottom() - b;
            }
            return l / d + "," + t / d + "," + r / d + "," + b / d + "," + Math.max(0, ime) / d;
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

    /** The destination the user made, as its uri, a line break and its file name. */
    public static synchronized String takeCreateUri() {
        String u = createUri;
        createUri = null;
        return u == null || activity == null ? null : u + "\n" + queryDisplayName(activity, Uri.parse(u));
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
