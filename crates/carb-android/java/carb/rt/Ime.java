package carb.rt;
import android.R.id;
import android.text.*;
import android.view.*;
import android.view.inputmethod.*;
/**
 * What the system's keyboard types into. The platform edits `text`; after each change Rust gets the whole of it, and says
 * if it must be something else.
 */
final class Ime extends View {
    private final Main on;
    private final Editable text = Editable.Factory.getInstance().newEditable("");
    private boolean open;
    /** Enter makes a line. */
    boolean lines;
    Ime(Main on) { super(on); this.on = on; setFocusableInTouchMode(true); setWillNotDraw(true); setDefaultFocusHighlightEnabled(false); }
    private InputMethodManager m() { return getContext().getSystemService(InputMethodManager.class); }
    void show(boolean open) {
        this.open = open;
        if (!open) { m().hideSoftInputFromWindow(getWindowToken(), 0); m().restartInput(this); return; }
        requestFocus();
        sync(true);
        come();
    }
    void come() { on.called = true; m().showSoftInput(this, 0); }
    /** Rust has the last word. `anew`: the keyboard forgets what it was composing. */
    void sync(boolean anew) {
        String now = Rust.text();
        if (!now.contentEquals(text)) { text.replace(0, text.length(), now); BaseInputConnection.removeComposingSpans(text); }
        Selection.setSelection(text, Rust.at(0), Rust.at(1));
        if (anew) m().restartInput(this); else tell();
    }
    private int a() { return BaseInputConnection.getComposingSpanStart(text); }
    private int b() { return BaseInputConnection.getComposingSpanEnd(text); }
    private void tell() { m().updateSelection(this, Selection.getSelectionStart(text), Selection.getSelectionEnd(text), a(), b()); }
    private void sent() {
        // the window has given way to another one of the app, and its keyboard says goodbye
        if (on.away()) return;
        Rust.write(text.toString(), Selection.getSelectionStart(text), Selection.getSelectionEnd(text), a(), b());
        tell();
        on.did(Rust.done());
    }
    @Override public boolean onCheckIsTextEditor() { return open; }
    @Override public InputConnection onCreateInputConnection(EditorInfo e) {
        if (!open) return null;
        e.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT | (lines ? InputType.TYPE_TEXT_FLAG_MULTI_LINE : 0);
        e.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN | (lines ? EditorInfo.IME_FLAG_NO_ENTER_ACTION : EditorInfo.IME_ACTION_DONE);
        e.initialSelStart = Selection.getSelectionStart(text);
        e.initialSelEnd = Selection.getSelectionEnd(text);
        e.setInitialSurroundingText(text);
        return new BaseInputConnection(this, true) {
            /** The platform puts these two around each change of the text that it makes, and a keyboard around several. */
            private int depth;
            @Override public boolean beginBatchEdit() { depth++; return true; }
            @Override public boolean endBatchEdit() { if (depth > 0 && --depth == 0) sent(); return depth > 0; }
            @Override public Editable getEditable() { return text; }
            /** A keyboard that knows no "done" sends a line, and it means the same. */
            @Override public boolean commitText(CharSequence s, int at) { return !lines && "\n".contentEquals(s) ? performEditorAction(0) : super.commitText(s, at); }
            /** Around this one it does not. */
            @Override public boolean setSelection(int a, int b) { beginBatchEdit(); super.setSelection(a, b); endBatchEdit(); return true; }
            @Override public boolean performEditorAction(int a) { on.key(KeyEvent.KEYCODE_ENTER, 0, 0); return true; }
            /** The buttons of a keyboard for the same things as in the menu. */
            @Override public boolean performContextMenuAction(int i) {
                int k = i == id.selectAll ? KeyEvent.KEYCODE_A : i == id.cut ? KeyEvent.KEYCODE_X : i == id.copy ? KeyEvent.KEYCODE_C : i == id.paste || i == id.pasteAsPlainText ? KeyEvent.KEYCODE_V : i == id.undo ? KeyEvent.KEYCODE_Z : i == id.redo ? KeyEvent.KEYCODE_Y : 0;
                return k != 0 && on.key(k, 0, KeyEvent.META_CTRL_ON);
            }
            @Override public ExtractedText getExtractedText(ExtractedTextRequest r, int flags) {
                ExtractedText t = new ExtractedText();
                t.text = text.toString();
                t.selectionStart = Selection.getSelectionStart(text);
                t.selectionEnd = Selection.getSelectionEnd(text);
                return t;
            }
        };
    }
}
