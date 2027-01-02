# School connections: golden files

From the file `school.json` that the Swift core of the Tabula mobile apps writes (same owner, `android/golden/`, revision `84fc4fdc`), taken 2027-01-02. Test input only; never edit by hand.

| File | Content |
|---|---|
| `scenarios.json` | 39 of its 161 scenarios, each line unchanged: "Random EduPage" (12), "Random calendar" (12), "Calendar that ends with exams", and for the student's own timetable "Own timetable", "Own credits" and "Random own timetable" (12). Steps with their input and, under `out`, the snapshot, what is kept of it (`kept`, only where it differs), the plan, and the database or its SHA-256 |
| `credits.json` | the 14 databases of "Own credits" and "AiS", each with `credits`: for every timetable with credits `[earned, all, weighted average or -1, subjects left out]`, in hundredths. Without the steps that led there |
| `week-and-exams.ics` | not from the phones: an invented week of lessons, one excursion and two exams, for the import in the app |

Everything in them is invented or random, except the public short name of one university inside an identifier. Checked before copying: every distinct text in the files.

**Left out:** what belongs to the connector of one system and comes with it ("AiS", "UIS", "Random AIS", "Numbers", every "MAIS" one, "University lists"); "EduPage fixture" and "EduPage university fixture", which are cut down from answers of real schools; the "Damaged" pages and "Scopes of links", which belong to later steps, and the four calendars that `mobile-golden/ics/` already holds as files.
