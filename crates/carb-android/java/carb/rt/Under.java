package carb.rt;
import android.view.*;
/**
 * A place under the window, which has a hole there: what a camera or a film brings into it goes to the screen without us. So it
 * goes on evenly whatever the app does, and costs it nothing.
 */
public final class Under implements SurfaceHolder.Callback {
    /** Where the pictures go, and what fits into it; `null`: it goes away. */
    public interface To { void has(Surface s, int w, int h); }
    private final To to;
    private SurfaceView view;
    private int wide, high;
    public Under(To to) { this.to = to; }
    public void clear() { if (view != null) { ((ViewGroup) view.getParent()).removeView(view); view = null; } }
    /** Pictures of this size are to come into it, also those of somebody new: `has` comes in any case. */
    public void fits(int w, int h) {
        if (Main.on == null) return;
        if (view != null && view.getContext() != Main.on) clear();
        if (view == null) {
            view = new SurfaceView(Main.on);
            view.getHolder().addCallback(this);
            // below all else that is in the window; as large as it is to be seen it becomes with the first picture
            ((ViewGroup) Main.on.findViewById(android.R.id.content)).addView(view, 0, new ViewGroup.MarginLayoutParams(1, 1));
        }
        SurfaceHolder s = view.getHolder();
        s.setFixedSize(w, h);
        // the system says nothing of what stays as it is
        if (w == wide && h == high) to.has(s.getSurface(), w, h);
    }
    /** So all of it lies in the window, whatever of that is seen; `false`: there is none. */
    public boolean at(int x, int y, int w, int h) {
        if (view == null) return false;
        ViewGroup.MarginLayoutParams p = (ViewGroup.MarginLayoutParams) view.getLayoutParams();
        p.leftMargin = x;
        p.topMargin = y;
        p.width = w;
        p.height = h;
        // at once, with the hole that goes there in this same moment, and not when Android next looks at all that is in the window
        view.layout(x, y, x + w, y + h);
        return true;
    }
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int w, int high) { wide = w; this.high = high; to.has(h.getSurface(), w, high); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { wide = 0; to.has(null, 0, 0); }
}
