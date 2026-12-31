package carb.full;
import android.view.*;
import carb.rt.*;
/** The bars of the system go, and come for a moment over the app when a finger draws them in. */
final class Full {
    private Full() {}
    /** The window that is so: one that is made anew is not. */
    private static Main who;
    @Called static int is() { return who != null && who == Main.on ? 1 : 0; }
    @Called static int set(int on) {
        if (Main.on == null) return 0;
        who = on != 0 ? Main.on : null;
        Window w = Main.on.getWindow();
        // not from here: if the bars are on their way, the system says in this very call where they are, and Rust, who has called us, is
        // told while it is not through yet
        w.getDecorView().post(() -> { WindowInsetsController c = w.getInsetsController(); if (on != 0) c.hide(WindowInsets.Type.systemBars()); else c.show(WindowInsets.Type.systemBars()); });
        return 1;
    }
}
