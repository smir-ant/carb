package carb.rt;
import android.content.Intent;
import android.os.Bundle;
/**
 * A window without a page: only what lies over the page (`sheet`) is seen, and behind it what the person was looking at. It goes
 * with that. A word that opens no such thing means the app itself.
 */
public final class Over extends Main {
    /** Something of ours has been seen in it; or it was, before the system ended the app. */
    private boolean stood;
    /** What it was opened with is said. */
    private boolean told;
    public Over() { over = this; }
    @Override protected void onCreate(Bundle state) { super.onCreate(state); stood = state != null; }
    @Override protected void onNewIntent(Intent i) { super.onNewIntent(i); stood = false; }
    @Override protected void onResume() { super.onResume(); told = true; did(Rust.done()); }
    @Override protected void onPause() { super.onPause(); told = false; }
    @Override public void did(int say) {
        super.did(say);
        // until the picture has a place nobody knows what is to be seen
        if (!told || place == null || isFinishing()) return;
        if ((say & GONE) == 0) { stood = true; return; }
        if (!stood) startActivity(new Intent(this, Main.class));
        finish();
    }
}
