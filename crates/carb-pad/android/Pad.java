package carb.pad;
import android.hardware.input.InputManager;
import android.os.*;
import android.view.*;
import carb.rt.*;
/** What a gamepad says goes to the window, as keys and as movements. While somebody reads it, it stops here. */
final class Pad implements InputManager.InputDeviceListener, Ahead.Hears {
    private static final Pad me = new Pad();
    private static boolean works, joined;
    private static int device = -1, held;
    private static final int[] sticks = new int[4], ends = new int[2];
    /** In the order of `Button`. */
    private static final int[] KEYS = {KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_BUTTON_B, KeyEvent.KEYCODE_BUTTON_X, KeyEvent.KEYCODE_BUTTON_Y, KeyEvent.KEYCODE_BUTTON_L1, KeyEvent.KEYCODE_BUTTON_R1, KeyEvent.KEYCODE_BUTTON_L2,
        KeyEvent.KEYCODE_BUTTON_R2, KeyEvent.KEYCODE_BUTTON_SELECT, KeyEvent.KEYCODE_BUTTON_START, KeyEvent.KEYCODE_BUTTON_THUMBL, KeyEvent.KEYCODE_BUTTON_THUMBR, KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN,
        KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT, KeyEvent.KEYCODE_BUTTON_MODE};
    @Called static int work(int on) {
        works = on != 0;
        InputManager m = Main.app.getSystemService(InputManager.class);
        m.unregisterInputDeviceListener(me);
        device = -1;
        if (!works || Main.on == null) return 0;
        m.registerInputDeviceListener(me, new Handler(Looper.getMainLooper()));
        if (!joined) Ahead.join(me);
        joined = true;
        return 0;
    }
    /** Whether it was one of a gamepad. */
    @Override public boolean hears(InputEvent e) {
        if (!works) return false;
        boolean stick = e.isFromSource(InputDevice.SOURCE_JOYSTICK), key = e instanceof KeyEvent;
        if (!stick && !e.isFromSource(InputDevice.SOURCE_GAMEPAD)) return false;
        if (e.getDeviceId() != device) { device = e.getDeviceId(); held = 0; sticks[0] = sticks[1] = sticks[2] = sticks[3] = ends[0] = ends[1] = 0; }
        if (key) {
            int i = 0, k = ((KeyEvent) e).getKeyCode();
            while (i < KEYS.length && KEYS[i] != k) i++;
            if (i == KEYS.length) return false;
            if (((KeyEvent) e).getAction() == KeyEvent.ACTION_UP) held &= ~(1 << i); else held |= 1 << i;
        } else {
            MotionEvent m = (MotionEvent) e;
            if (m.getAction() != MotionEvent.ACTION_MOVE) return false;
            sticks[0] = at(m, MotionEvent.AXIS_X); sticks[1] = at(m, MotionEvent.AXIS_Y); sticks[2] = at(m, MotionEvent.AXIS_Z); sticks[3] = at(m, MotionEvent.AXIS_RZ);
            // some call them the brake and the gas
            ends[0] = Math.max(at(m, MotionEvent.AXIS_LTRIGGER), at(m, MotionEvent.AXIS_BRAKE));
            ends[1] = Math.max(at(m, MotionEvent.AXIS_RTRIGGER), at(m, MotionEvent.AXIS_GAS));
            // the cross is two axes on most, and keys on the others
            int x = at(m, MotionEvent.AXIS_HAT_X), y = at(m, MotionEvent.AXIS_HAT_Y);
            if (has(m, MotionEvent.AXIS_HAT_X)) held = held & ~0xf000 | (y < -512 ? 0x1000 : 0) | (y > 512 ? 0x2000 : 0) | (x < -512 ? 0x4000 : 0) | (x > 512 ? 0x8000 : 0);
        }
        is(sticks[0], sticks[1], sticks[2], sticks[3], ends[0], ends[1], held);
        return true;
    }
    private static int at(MotionEvent m, int axis) { return Math.round(m.getAxisValue(axis) * 1024); }
    private static boolean has(MotionEvent m, int axis) { InputDevice d = m.getDevice(); return d != null && d.getMotionRange(axis, m.getSource()) != null; }
    @Override public void onInputDeviceAdded(int id) {}
    @Override public void onInputDeviceChanged(int id) {}
    @Override public void onInputDeviceRemoved(int id) { if (id == device) { device = -1; none(); } }
    private static native void is(int a, int b, int c, int d, int l, int r, int buttons);
    private static native void none();
}
