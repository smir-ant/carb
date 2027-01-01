package carb.veil;
import android.view.WindowManager;
import carb.rt.*;
/** A word to the window; one that is made anew hears it again. */
final class Veil implements Main.Part {
    private static int is;
    private static Veil hears;
    @Called static int work(int on) {
        is = on;
        if (hears == null) Main.parts.add(hears = new Veil());
        if (Main.on == null) return 0;
        Main.on.getWindow().setFlags(on != 0 ? WindowManager.LayoutParams.FLAG_SECURE : 0, WindowManager.LayoutParams.FLAG_SECURE);
        return 1;
    }
    @Override public void front(boolean in) { if (in) work(is); }
}
