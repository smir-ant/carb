package carb.share;
import android.content.*;
import android.database.*;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import java.io.*;
import java.util.List;
import carb.rt.Main;
/**
 * The files that have gone out, for those who were given their addresses: only to read, and nothing else of the app. All that is
 * known of a file stands in its address, so it is the same when the app was started for this alone.
 */
public final class Shared extends ContentProvider {
    private static File room;
    static File room() { return room; }
    /** `content://…/number/kind/name`. */
    static Uri address(long n, String kind, String name) { return new Uri.Builder().scheme("content").authority(Main.app.getPackageName() + ".share").appendPath(Long.toString(n)).appendPath(kind).appendPath(name).build(); }
    /** A number and never a path. */
    private static File file(Uri u) { return new File(room, Long.toString(Long.parseLong(u.getPathSegments().get(0)))); }

    @Override public boolean onCreate() { room = new File(getContext().getCacheDir(), "share"); return true; }
    @Override public String getType(Uri u) { List<String> s = u.getPathSegments(); return s.size() == 3 ? s.get(1) : null; }
    @Override public ParcelFileDescriptor openFile(Uri u, String how) throws FileNotFoundException {
        if (!how.equals("r")) throw new SecurityException("only to read");
        return ParcelFileDescriptor.open(file(u), ParcelFileDescriptor.MODE_READ_ONLY);
    }
    @Override public Cursor query(Uri u, String[] what, String where, String[] with, String order) {
        String[] all = what != null ? what : new String[] { OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE };
        Object[] row = new Object[all.length];
        for (int i = 0; i < all.length; i++) row[i] = all[i].equals(OpenableColumns.DISPLAY_NAME) ? u.getLastPathSegment() : all[i].equals(OpenableColumns.SIZE) ? (Object) file(u).length() : null;
        MatrixCursor c = new MatrixCursor(all, 1);
        c.addRow(row);
        return c;
    }
    @Override public Uri insert(Uri u, ContentValues v) { return null; }
    @Override public int delete(Uri u, String where, String[] with) { return 0; }
    @Override public int update(Uri u, ContentValues v, String where, String[] with) { return 0; }
}
