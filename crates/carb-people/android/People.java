package carb.people;
import android.app.Activity;
import android.content.Intent;
import android.database.Cursor;
import android.provider.ContactsContract.CommonDataKinds.*;
import carb.rt.*;
/** The app that has the contacts shows them, and lets us read the one line that was chosen. */
final class People {
    private static final int CODE = 0x5045;
    static { Main.parts.add(new Main.Part() { @Override public void answered(int code, int result, Intent data) { if (code == CODE) read(result == Activity.RESULT_OK ? data : null); } }); }
    @Called static int ask(int mail) { return Main.goes(new Intent(Intent.ACTION_PICK, mail != 0 ? Email.CONTENT_URI : Phone.CONTENT_URI), CODE) ? 1 : 0; }
    private static void read(Intent i) {
        // both kinds have their line in the same place
        if (i != null && i.getData() != null) try (Cursor c = Main.app.getContentResolver().query(i.getData(), new String[] {Phone.DISPLAY_NAME, Phone.NUMBER}, null, null, null)) {
            if (c != null && c.moveToFirst()) { came(says(c, 0), says(c, 1)); return; }
        } catch (RuntimeException e) { /* it was taken away meanwhile */ }
        came("", "");
    }
    private static String says(Cursor c, int i) { String s = c.getString(i); return s == null ? "" : s; }
    private static native void came(String name, String at);
}
