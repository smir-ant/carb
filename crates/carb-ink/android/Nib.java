package carb.ink;
import android.view.*;
import carb.rt.*;
/** How hard a pen is pressed: the window hears where it is, and this goes ahead of that. */
final class Nib implements Ahead.Hears {
    @Called static int begin() { Ahead.join(new Nib()); return 0; }
    @Override public boolean hears(InputEvent in) {
        if (!(in instanceof MotionEvent) || !in.isFromSource(InputDevice.SOURCE_CLASS_POINTER)) return false;
        MotionEvent e = (MotionEvent) in;
        int i = e.getActionIndex(), tool = e.getToolType(i), n = e.getHistorySize();
        boolean turned = tool == MotionEvent.TOOL_TYPE_ERASER, pen = turned || tool == MotionEvent.TOOL_TYPE_STYLUS;
        for (int j = 0; j <= n; j++) is((int) (j < n ? e.getHistoricalEventTime(j) : e.getEventTime()), !pen ? 0 : Math.max(1, Math.min(255, Math.round((j < n ? e.getHistoricalPressure(i, j) : e.getPressure(i)) * 255))), turned ? 1 : 0);
        return false;
    }
    private static native void is(int ms, int press, int turned);
}
