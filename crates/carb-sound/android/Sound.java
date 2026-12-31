package carb.sound;
import android.media.*;
import android.os.Process;
import carb.rt.*;
import java.nio.*;
/**
 * A thread and a track, while something sounds. It is as loud as music is: a sound of the app itself, which the keys at the
 * side of the phone make louder and which is heard when the bell is off, as in a game. The sounds of the system (`SONIFICATION`)
 * fall silent with the bell, and there is no key for them.
 */
final class Sound extends Thread {
    @Called static int work() { new Sound().start(); return 0; }
    /** Frames that wait for the device: as few as this phone manages without a gap, learned from one sound to the next. */
    private static int room;
    @Override public void run() {
        Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO);
        // the pace of the device that is used now: at another one the system takes a longer way
        int rate = AudioTrack.getNativeOutputSampleRate(AudioManager.STREAM_MUSIC), side = AudioFormat.CHANNEL_OUT_STEREO, kind = AudioFormat.ENCODING_PCM_16BIT;
        String burst = Main.app.getSystemService(AudioManager.class).getProperty(AudioManager.PROPERTY_OUTPUT_FRAMES_PER_BUFFER);
        int n = burst == null ? 256 : Integer.parseInt(burst), usual = AudioTrack.getMinBufferSize(rate, side, kind);
        ByteBuffer b = ByteBuffer.allocateDirect(4 * n).order(ByteOrder.nativeOrder());
        // the system may take a track away: another one goes on
        for (int i = 0; i < 20; i++) {
            AudioTrack t;
            try {
                t = new AudioTrack.Builder().setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                    .setAudioFormat(new AudioFormat.Builder().setEncoding(kind).setSampleRate(rate).setChannelMask(side).build())
                    .setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY).setBufferSizeInBytes(Math.max(32 * n, usual)).build();
            } catch (UnsupportedOperationException | IllegalArgumentException e) { break; }
            // the short way is not always given, and the long one needs all of it
            if (t.getPerformanceMode() == AudioTrack.PERFORMANCE_MODE_LOW_LATENCY) t.setBufferSizeInFrames(room = Math.max(room, 2 * n));
            t.play();
            for (int ok = 0, dry = 0; ok >= 0;) {
                int[] f = frames(rate, n);
                if (f.length == 0) { t.release(); return; }
                b.clear();
                b.asIntBuffer().put(f);
                ok = t.write(b, 4 * n, AudioTrack.WRITE_BLOCKING);
                if (t.getUnderrunCount() > dry) { dry = t.getUnderrunCount(); t.setBufferSizeInFrames(room = t.getBufferSizeInFrames() + n); }
            }
            t.release();
        }
        over();
    }
    private static native int[] frames(int rate, int n);
    /** There is nothing to sound with. */
    private static native int over();
}
