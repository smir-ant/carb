package carb.widget;
import android.content.Intent;
import android.widget.*;
import carb.rt.Away;
/** What moves in a widget. The home screen takes it strip by strip, on a thread of its own. */
public final class Strips extends RemoteViewsService {
    @Override public RemoteViewsFactory onGetViewFactory(Intent i) {
        Away.start(this);
        return new RemoteViewsFactory() {
            private volatile RemoteViews[] all = {};
            @Override public void onCreate() {}
            @Override public void onDestroy() {}
            @Override public void onDataSetChanged() { all = Home.strips(i.getIntExtra(Home.AT, 0), i.getBooleanExtra(Home.LIES, false)); }
            @Override public int getCount() { return all.length; }
            @Override public RemoteViews getViewAt(int n) { RemoteViews[] now = all; return n < now.length ? now[n] : null; }
            @Override public RemoteViews getLoadingView() { return null; }
            @Override public int getViewTypeCount() { return 2; }
            @Override public long getItemId(int n) { return n; }
            @Override public boolean hasStableIds() { return true; }
        };
    }
}
