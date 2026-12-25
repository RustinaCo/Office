package net.craftsuite.deckcraft;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.res.Resources;
import android.database.Cursor;
import android.graphics.Rect;
import android.net.Uri;
import android.os.Build;
import android.provider.OpenableColumns;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.FrameLayout;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Native-side Android services for the Rustina Slides Rust core. All methods are
 * static, fire-and-forget friendly (results are polled, never callbacks), so
 * the Rust side needs no activity-result plumbing.
 */
public class AndroidBridge {
    private static Activity activity;
    private static EditText edit;
    private static String mirror = "";
    private static boolean done = false;
    private static boolean programmaticUpdate = false;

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
            edit.setLayoutParams(new FrameLayout.LayoutParams(120, 120));
            edit.setAlpha(0.0f);
            edit.setCursorVisible(false);
            edit.setBackground(null);
            edit.setVisibility(View.GONE);
            edit.setSingleLine(false);
            edit.setImeOptions(EditorInfo.IME_ACTION_NONE
                    | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN);
            edit.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE);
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
                    if (!programmaticUpdate) {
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
        activity.runOnUiThread(() -> {
            programmaticUpdate = true;
            try {
                edit.setVisibility(View.VISIBLE);
                edit.setText(seed);
                mirror = seed;
                edit.setSelection(edit.getText().length());
            } finally {
                programmaticUpdate = false;
            }
            edit.setFocusable(true);
            edit.setFocusableInTouchMode(true);
            edit.setShowSoftInputOnFocus(true);
            edit.requestFocusFromTouch();
            edit.postDelayed(
                    () -> {
                        InputMethodManager imm2 =
                                (InputMethodManager) activity.getSystemService(Context.INPUT_METHOD_SERVICE);
                        if (imm2 != null) {
                            imm2.showSoftInput(edit, InputMethodManager.SHOW_IMPLICIT);
                        }
                    },
                    120);
        });
    }

    /** Updates the hidden overlay text without re-opening or re-focusing the keyboard. */
    public static void imeSetText(final String text) {
        if (activity == null || edit == null) return;
        final String val = text == null ? "" : text;
        activity.runOnUiThread(() -> {
            if (val.equals(mirror)) return;
            programmaticUpdate = true;
            try {
                edit.setText(val);
                mirror = val;
                edit.setSelection(edit.getText().length());
            } finally {
                programmaticUpdate = false;
            }
        });
    }

    /** Re-request the keyboard while the overlay owns the session (cheap once shown). */
    public static void imeShow() {
        if (activity == null || edit == null) return;
        activity.runOnUiThread(() -> {
            try {
                edit.setVisibility(View.VISIBLE);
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
            edit.setVisibility(View.GONE);
        });
    }

    // ---- clipboard --------------------------------------------------------

    public static void putText(final String s) {
        if (activity == null) return;
        final String text = s == null ? "" : s;
        activity.runOnUiThread(() -> {
            try {
                ClipboardManager cm =
                        (ClipboardManager) activity.getSystemService(Context.CLIPBOARD_SERVICE);
                if (cm != null) {
                    cm.setPrimaryClip(ClipData.newPlainText("Rustina Slides", text));
                }
            } catch (Exception ignored) {
            }
        });
    }

    public static String getText() {
        try {
            if (activity == null) return null;
            final AtomicReference<String> out = new AtomicReference<>(null);
            final CountDownLatch latch = new CountDownLatch(1);
            activity.runOnUiThread(() -> {
                try {
                    ClipboardManager cm =
                            (ClipboardManager) activity.getSystemService(Context.CLIPBOARD_SERVICE);
                    if (cm != null && cm.hasPrimaryClip()) {
                        ClipData clip = cm.getPrimaryClip();
                        if (clip != null && clip.getItemCount() > 0) {
                            CharSequence t = clip.getItemAt(0).coerceToText(activity);
                            out.set(t == null ? null : t.toString());
                        }
                    }
                } catch (Exception ignored) {
                } finally {
                    latch.countDown();
                }
            });
            latch.await(200, TimeUnit.MILLISECONDS);
            return out.get();
        } catch (Exception e) {
            return null;
        }
    }

    // ---- system bars: solid + contrasting icons, never hidden --------------

    public static void styleBars(final boolean dark) {
        if (activity == null) return;
        activity.runOnUiThread(() -> {
            try {
                Window w = activity.getWindow();
                int bar = dark ? 0xFF000000 : 0xFFFFFFFF;
                w.setStatusBarColor(bar);
                w.setNavigationBarColor(bar);
                if (Build.VERSION.SDK_INT >= 30) {
                    WindowInsetsController c = w.getInsetsController();
                    if (c != null) {
                        int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                                | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                        c.setSystemBarsAppearance(dark ? 0 : mask, mask);
                    }
                } else {
                    View decor = w.getDecorView();
                    int vis = decor.getSystemUiVisibility();
                    int flags = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                            | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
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
     * Supports API 30+ (systemBars + displayCutout + ime) and API 24-29 fallback.
     */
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

    private static int dimenPx(Resources res, String name) {
        int id = res.getIdentifier(name, "dimen", "android");
        return id == 0 ? 0 : res.getDimensionPixelSize(id);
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
    private static byte[] openBytes;
    private static String openUri;
    private static String createUri;

    private static String queryDisplayName(android.content.Context ctx, Uri uri) {
        try (Cursor c = ctx.getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return c.getString(idx);
            }
        } catch (Exception ignored) {
        }
        return "";
    }
    private static boolean cancelled = false;

    /** Called on the UI thread by {@link FilePickerActivity}. */
    public static synchronized void stashOpen(Context ctx, Uri uri) {
        openName = null;
        openBytes = null;
        openUri = uri == null ? null : uri.toString();
        try (Cursor c = ctx.getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) openName = c.getString(idx);
            }
        } catch (Exception e) {
            openName = null;
        }
        try (InputStream in = ctx.getContentResolver().openInputStream(uri);
                ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            if (in == null) return;
            byte[] buf = new byte[65536];
            int n;
            while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            openBytes = out.toByteArray();
        } catch (Exception e) {
            openBytes = null;
        }
        if (openName == null) openName = "shared-file";
        cancelled = false;
    }

    /** Called on the UI thread by {@link FilePickerActivity}. */
    public static synchronized void stashCreate(Uri uri) {
        createUri = uri == null ? null : uri.toString();
        cancelled = false;
    }

    /** Called on the UI thread by {@link FilePickerActivity}. */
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
        try {
            Uri u = Uri.parse(uri);
            try (OutputStream os = activity.getContentResolver().openOutputStream(u, "wt")) {
                if (os == null) return false;
                os.write(data);
                return true;
            } catch (Exception truncateErr) {
                try (OutputStream os = activity.getContentResolver().openOutputStream(u, "w")) {
                    if (os == null) return false;
                    os.write(data);
                    return true;
                }
            }
        } catch (Exception e) {
            return false;
        }
    }

    // ---- inbound VIEW / SEND intent (checked for new intents on resume) ---

    private static Intent lastInboundIntent = null;
    private static String inboundName;
    private static byte[] inboundBytes;
    private static String inboundUri;

    public static synchronized String inboundName(Activity act) {
        readInbound(act);
        String n = inboundName;
        inboundName = null;
        return n;
    }

    public static synchronized String inboundUri(Activity act) {
        readInbound(act);
        String u = inboundUri;
        inboundUri = null;
        return u;
    }

    public static synchronized byte[] inboundBytes(Activity act) {
        readInbound(act);
        byte[] b = inboundBytes;
        inboundBytes = null;
        return b;
    }

    private static void readInbound(Activity act) {
        try {
            Intent intent = act.getIntent();
            if (intent == null || intent == lastInboundIntent) return;
            String action = intent.getAction();
            Uri uri = null;
            if (Intent.ACTION_VIEW.equals(action)) {
                uri = intent.getData();
            } else if (Intent.ACTION_SEND.equals(action)) {
                uri = intent.getParcelableExtra(Intent.EXTRA_STREAM);
            } else {
                return;
            }
            if (uri == null) return;
            lastInboundIntent = intent;
            inboundUri = uri.toString();
            inboundName = null;
            inboundBytes = null;
            try (Cursor c = act.getContentResolver().query(uri, null, null, null, null)) {
                if (c != null && c.moveToFirst()) {
                    int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                    if (idx >= 0) inboundName = c.getString(idx);
                }
            }
            try (InputStream in = act.getContentResolver().openInputStream(uri);
                    ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                if (in == null) return;
                byte[] buf = new byte[65536];
                int n;
                while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
                inboundBytes = out.toByteArray();
            }
            if (inboundName == null) inboundName = "shared-file";
        } catch (Exception e) {
            inboundName = null;
            inboundBytes = null;
            inboundUri = null;
        }
    }
}
