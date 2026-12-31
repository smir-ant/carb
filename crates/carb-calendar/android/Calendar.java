package carb.calendar;
import android.content.*;
import android.provider.CalendarContract;
import android.provider.CalendarContract.Events;
import carb.rt.*;
import java.time.*;
/** The app that has the calendar shows it, filled in. */
final class Calendar {
    @Called static int add(String title, String place, String note, int day, int minute, int minutes) {
        // a whole day is one of the world, and no hour of it is meant
        ZonedDateTime from = LocalDate.ofEpochDay(day).atStartOfDay().plusMinutes(minute).atZone(minutes == 0 ? ZoneOffset.UTC : ZoneId.systemDefault());
        Intent i = new Intent(Intent.ACTION_INSERT, Events.CONTENT_URI).putExtra(Events.TITLE, title).putExtra(Events.EVENT_LOCATION, place).putExtra(Events.DESCRIPTION, note)
            .putExtra(CalendarContract.EXTRA_EVENT_ALL_DAY, minutes == 0).putExtra(CalendarContract.EXTRA_EVENT_BEGIN_TIME, from.toInstant().toEpochMilli())
            .putExtra(CalendarContract.EXTRA_EVENT_END_TIME, from.plusMinutes(minutes == 0 ? 1440 : minutes).toInstant().toEpochMilli());
        return Main.goes(i, -1) ? 1 : 0;
    }
}
