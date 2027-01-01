package carb.rt;
import android.view.*;
import java.lang.reflect.*;
import java.util.*;
/** Parts that hear what a person does before the window does. Only where one has joined is there anything between the two. */
public final class Ahead {
    public interface Hears { /** `true`: that was not for the window. */ boolean hears(InputEvent e); }
    private static final List<Hears> all = new ArrayList<>();
    /** The window that has us. */
    private static Window at;
    private Ahead() {}
    public static void join(Hears h) {
        if (all.isEmpty()) Main.parts.add(new Main.Part() { @Override public void front(boolean is) { if (is) comes(); } });
        all.add(h);
        comes();
    }
    private static void comes() {
        if (Main.on == null || Main.on.getWindow() == at) return;
        at = Main.on.getWindow();
        Window.Callback was = at.getCallback();
        at.setCallback((Window.Callback) Proxy.newProxyInstance(Ahead.class.getClassLoader(), new Class<?>[] {Window.Callback.class}, (x, m, a) -> {
            if (a != null && a.length == 1 && a[0] instanceof InputEvent) for (Hears h : all) if (h.hears((InputEvent) a[0])) return true;
            try { return m.invoke(was, a); } catch (InvocationTargetException e) { throw e.getCause(); }
        }));
    }
}
