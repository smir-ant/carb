package carb.mic;
import android.Manifest;
import android.content.pm.PackageManager;
import android.media.*;
import android.os.Process;
import carb.rt.*;
import java.nio.*;
/** A thread that listens, while somebody wants to hear. There is never more than one that has the microphone. */
final class Mic extends Thread {
    private static final String MAY = Manifest.permission.RECORD_AUDIO;
    private static volatile Mic now;
    /** As `Leave`, and 4 this machine has none. */
    @Called static int state() { return Main.app.getPackageManager().hasSystemFeature(PackageManager.FEATURE_MICROPHONE) ? Leave.is(MAY) : Leave.CANNOT; }
    @Called static int ask() { return state() == Leave.CANNOT ? Leave.CANNOT : Leave.ask(MAY); }
    @Called static int work(int on) {
        if (on != 0) { Mic was = now; now = new Mic(was); now.start(); } else now = null;
        return on;
    }
    /** Who had it before. */
    private final Mic was;
    private Mic(Mic was) { this.was = was; }
    @Override public void run() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO);
        final int rate = 16000, side = AudioFormat.CHANNEL_IN_MONO, kind = AudioFormat.ENCODING_PCM_16BIT;
        // a fiftieth of a second
        ByteBuffer b = ByteBuffer.allocateDirect(2 * rate / 50).order(ByteOrder.nativeOrder());
        while (now == this) {
            // the system may take it away, and gives it back
            AudioRecord r = new AudioRecord(MediaRecorder.AudioSource.MIC, rate, side, kind, Math.max(AudioRecord.getMinBufferSize(rate, side, kind), 10 * b.capacity()));
            if (r.getState() == AudioRecord.STATE_INITIALIZED) {
                r.startRecording();
                for (int n = 1; n > 0 && now == this;) { n = r.read(b, b.capacity()); if (n > 0) heard(b, n); }
            }
            r.release();
            if (now == this) android.os.SystemClock.sleep(500);
        }
    }
    private static native int heard(ByteBuffer b, int n);
}
