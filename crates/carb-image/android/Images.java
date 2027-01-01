package carb.image;
import android.graphics.*;
import android.os.*;
import carb.rt.*;
import java.nio.ByteBuffer;
import java.util.concurrent.ForkJoinPool;
/** Reads a picture as the system does. The file and the room for its points are memory of Rust; `job` is the name of both. */
final class Images {
    @Called static int begin(long job) {
        ForkJoinPool.commonPool().execute(() -> { is(job, read(job)); });
        return 0;
    }
    private static int read(long job) {
        try {
            Bitmap b = ImageDecoder.decodeBitmap(ImageDecoder.createSource(file(job)), (d, about, source) -> {
                long size = fit(job, about.getSize().getWidth(), about.getSize().getHeight());
                d.setTargetSize((int) (size >> 32), (int) size);
                d.setTargetColorSpace(ColorSpace.get(ColorSpace.Named.SRGB));
                d.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
                // of a file cut off, what there is
                d.setOnPartialImageListener(why -> true);
            });
            if (b.getConfig() != Bitmap.Config.ARGB_8888) b = b.copy(Bitmap.Config.ARGB_8888, false);
            b.copyPixelsToBuffer(room(job));
            return 1;
        } catch (Throwable e) {
            // no picture, or one that this memory does not hold: whatever it is, the app goes on without it
            return 0;
        }
    }
    private static native ByteBuffer file(long job);
    private static native long fit(long job, int w, int h);
    private static native ByteBuffer room(long job);
    private static native void is(long job, int ok);
}
