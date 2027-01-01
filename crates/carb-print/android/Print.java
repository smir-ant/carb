package carb.print;
import android.content.pm.PackageManager;
import android.os.*;
import android.print.*;
import android.print.PrintAttributes.*;
import java.io.*;
import carb.rt.*;
/** Asks for the pages when the print window has a paper, and again when that is another one. */
final class Print extends PrintDocumentAdapter {
    /** The window that is open, and who waits for the pages there. */
    private static Print is;
    private final String name;
    private LayoutResultCallback waits;
    private byte[] file;
    private Print(String name) { this.name = name; }

    @Called static int can() { return Main.app.getPackageManager().hasSystemFeature(PackageManager.FEATURE_PRINTING) ? 1 : 0; }
    @Called static int show(String name) {
        if (Main.on == null || Main.on.isDestroyed()) return 0;
        Main.on.getSystemService(PrintManager.class).print(name, is = new Print(name), null);
        return 1;
    }
    /** What `wants` has asked for. */
    @Called static int made(int many, byte[] all) {
        if (is == null || is.waits == null) return 0;
        is.file = all;
        is.waits.onLayoutFinished(new PrintDocumentInfo.Builder(is.name + ".pdf").setPageCount(many).build(), true);
        is.waits = null;
        return 1;
    }
    private static native int wants(int w, int h, int top, int right, int bottom, int left);

    @Override public void onLayout(PrintAttributes old, PrintAttributes now, CancellationSignal stop, LayoutResultCallback c, Bundle more) {
        MediaSize m = now.getMediaSize();
        Margins e = now.getMinMargins();
        waits = c;
        Away.did(e == null ? wants(m.getWidthMils(), m.getHeightMils(), 0, 0, 0, 0) : wants(m.getWidthMils(), m.getHeightMils(), e.getTopMils(), e.getRightMils(), e.getBottomMils(), e.getLeftMils()));
        // the app has answered by now, if it answers
        if (waits != null) c.onLayoutFailed(null);
    }
    /** All pages, whichever are wanted: the system takes those out of the file. */
    @Override public void onWrite(PageRange[] pages, ParcelFileDescriptor to, CancellationSignal stop, WriteResultCallback c) {
        byte[] all = file;
        // whoever reads it may take its time
        new Thread(() -> {
            try (OutputStream out = new ParcelFileDescriptor.AutoCloseOutputStream(to)) { out.write(all); } catch (IOException e) { c.onWriteFailed(null); return; }
            c.onWriteFinished(new PageRange[] { PageRange.ALL_PAGES });
        }).start();
    }
    @Override public void onFinish() { if (is == this) is = null; }
}
