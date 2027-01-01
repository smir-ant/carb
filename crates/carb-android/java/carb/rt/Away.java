package carb.rt;
import android.app.Application;
import android.content.Context;
import android.os.*;
import java.util.concurrent.*;
/** What a part needs of the app, whether its window is there or not: a notice has come, a widget is to be painted. */
public final class Away {
    private Away() {}
    private static final Runnable look = () -> did(Rust.news());
    /** From any thread: once this one is through with what it does, the app looks again. */
    @Called static int news() { if (!Main.main.hasCallbacks(look)) Main.main.post(look); return 0; }
    static void looked() { Main.main.removeCallbacks(look); }
    /** For what waits for the disk: one after another in their order, on a thread that is there only as long as there is something to do. */
    public static Executor turn() { return new ThreadPoolExecutor(0, 1, 1, TimeUnit.SECONDS, new LinkedBlockingQueue<>()); }
    /** Without a window, unless the app runs already. */
    public static void start(Context c) {
        if (Main.app != null) return;
        Main.app = (Application) c.getApplicationContext();
        Rust.start(c.getFilesDir().getPath());
        did(Main.env(Main.app, c.getResources().getConfiguration()));
    }
    /** What Rust asks for, whether there is a window or not. */
    public static void did(int say) {
        if (Main.on != null && !Main.on.isDestroyed()) { Main.on.did(say); return; }
        while ((say & Main.SAVE) != 0) { Rust.save(); say = Rust.done(); }
    }
}
