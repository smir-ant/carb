package carb.rt;
import android.view.Surface;
/**
 * The whole border with Rust: `sys.rs` has the other half. What is only numbers goes through one door, `on`, with a number for
 * what it means; most answers are the bits of `Main.did`.
 */
public final class Rust {
    static { System.loadLibrary("app"); }
    private Rust() {}
    public static native int on(int what, int a, int b, int c, int d);
    public static native void hears(int what, String s, int a, int b, int c, int d);
    public static native String says(int what);
    public static native int window(Surface s, int w, int h);
    /** Whether the window is in front. */
    static int seen(int is) { return on(0, is, 0, 0, 0); }
    /** A part has something new, or the time has come that `at(4)` said: the app looks again. */
    static int news() { return on(1, 0, 0, 0, 0); }
    /** `how`: 1 the system is dark, 2 nothing is to move, 4 there is no page of ours in the window. */
    static int env(int dp256, int sp256, int how) { return on(2, dp256, sp256, how, 0); }
    static int safe(int top, int right, int bottom, int left, boolean solid) { return on(solid ? 4 : 3, top, right, bottom, left); }
    static int redraw() { return on(5, 0, 0, 0, 0); }
    static int frame(long nanos) { return on(6, (int) (nanos / 1000000), 0, 0, 0); }
    /** After `text`: where the selection began, the cursor, and what is still composed. After `Main.WAKE`, 4: in how many milliseconds. */
    static int at(int i) { return on(7, i, 0, 0, 0); }
    static int key(int code, int character, int held) { return on(8, code, character, held, 0); }
    static void mouse(int inside, float x, float y) { on(9, inside, (int) x, (int) y, 0); }
    static void wheel(float x, float y, float to, float by, boolean zooms) { on(zooms ? 11 : 10, (int) x, (int) y, (int) (to * 256), (int) (by * 256)); }
    static int done() { return on(12, 0, 0, 0, 0); }
    static void touch(int kind, int id, float x, float y, long ms) { on(16 + kind, id, (int) x, (int) y, (int) ms); }
    /** Where the app keeps what it keeps; before anything else. */
    static void start(String dir) { hears(0, dir, 0, 0, 0, 0); }
    /** What the keyboard has now: where the selection began, the cursor, and what is still composed (-1: nothing). */
    static void write(String text, int from, int at, int a, int b) { hears(1, text, from, at, a, b); }
    static void paste(String text) { hears(2, text, 0, 0, 0, 0); }
    /** What the keyboard must have. */
    static String text() { return says(0); }
    static String copied() { return says(1); }
    /** Writes down what `Main.SAVE` announced; any thread, one at a time. Only an app that keeps something has it. */
    public static synchronized native int save();
}
