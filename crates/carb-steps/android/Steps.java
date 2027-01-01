package carb.steps;
import android.Manifest;
import android.hardware.*;
import carb.rt.*;
/** The counter of this phone. It counts whether anybody listens or not, and says at once how many there are. */
final class Steps implements SensorEventListener {
    private static final String RIGHT = Manifest.permission.ACTIVITY_RECOGNITION;
    private static final SensorManager m = Main.app.getSystemService(SensorManager.class);
    private static final Sensor s = m.getDefaultSensor(Sensor.TYPE_STEP_COUNTER);
    private static final Steps me = new Steps();
    private Steps() {}
    /** As `Leave`, and 4: this phone has none. */
    @Called static int state() { return s == null ? Leave.CANNOT : Leave.is(RIGHT); }
    @Called static int ask() { return s == null ? Leave.CANNOT : Leave.ask(RIGHT); }
    @Called static int work(int on) {
        if (on == 0) { m.unregisterListener(me); return 1; }
        return m.registerListener(me, s, SensorManager.SENSOR_DELAY_NORMAL) ? 1 : 0;
    }
    @Override public void onSensorChanged(SensorEvent e) { counted((int) e.values[0]); }
    @Override public void onAccuracyChanged(Sensor s, int how) {}
    private static native void counted(int n);
}
