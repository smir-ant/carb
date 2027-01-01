package carb.sense;
import android.hardware.*;
import carb.rt.*;
/** The sensors of this phone, each while it is wanted. */
final class Sense implements SensorEventListener {
    private static final int[] TYPE = { Sensor.TYPE_ACCELEROMETER, Sensor.TYPE_GYROSCOPE, Sensor.TYPE_ROTATION_VECTOR, Sensor.TYPE_LIGHT,
        Sensor.TYPE_PROXIMITY, Sensor.TYPE_PRESSURE, Sensor.TYPE_AMBIENT_TEMPERATURE, Sensor.TYPE_RELATIVE_HUMIDITY };
    /** What makes of each number a whole one worth having: 1/1000, 1/100 of a degree in a radian, one, 1/100. */
    private static final float DEGREES = (float) (18000 / Math.PI);
    private static final float[] BY = { 1000, DEGREES, DEGREES, 1, 1, 100, 100, 100 };
    private static final Sense[] all = new Sense[TYPE.length];
    private final int what;
    private final float[] turned = new float[9], angle = new float[3];
    private Sense(int what) { this.what = what; }
    /** 0: this phone has none. */
    @Called static int work(int what, int on) {
        SensorManager m = Main.app.getSystemService(SensorManager.class);
        if (all[what] == null) all[what] = new Sense(what);
        if (on == 0) { m.unregisterListener(all[what]); return 1; }
        Sensor s = m.getDefaultSensor(TYPE[what]);
        return s != null && m.registerListener(all[what], s, what < 3 ? SensorManager.SENSOR_DELAY_GAME : SensorManager.SENSOR_DELAY_NORMAL) ? 1 : 0;
    }
    @Override public void onSensorChanged(SensorEvent e) {
        float[] v = e.values;
        if (what == 2) {
            SensorManager.getRotationMatrixFromVector(turned, v);
            SensorManager.getOrientation(turned, v = angle);
            if (v[0] < 0) v[0] += (float) (2 * Math.PI);
        }
        // it tells the centimetres; most only know whether there is anything, and say 0 or the most they can
        if (what == 4) v[0] = v[0] < Math.min(e.sensor.getMaximumRange(), 5) ? 1 : 0;
        felt(what, v[0] * BY[what], what > 2 ? 0 : v[1] * BY[what], what > 2 ? 0 : v[2] * BY[what]);
    }
    @Override public void onAccuracyChanged(Sensor s, int how) {}
    private static native void felt(int what, float x, float y, float z);
}
