package carb.link;
import android.content.Intent;
import carb.rt.*;
final class Link {
    private Link() {}
    @Called static int begin() {
        Main.parts.add(new Main.Part() {
            @Override public void front(boolean is) {
                Intent i = is ? Main.on.opened("carb.link.Link") : null;
                // any app may open it so, and with nothing
                if (i != null && i.getData() != null) came(i.getData().toString());
            }
        });
        return 0;
    }
    private static native void came(String what);
}
