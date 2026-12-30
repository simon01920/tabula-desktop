# Desktop-only interface texts

317 texts have no equivalent in the mobile string catalogue. Source of truth: `desktop.json` (`untranslated` and `review` list the languages).

| Language | State |
|---|---|
| en | source |
| sk, cs | proposed, awaiting the owner's review |
| de | **untranslated**: all 314 show the English text |
| fr | **untranslated**: all 314 show the English text |
| hu | **untranslated**: all 314 show the English text |
| ja | **untranslated**: all 314 show the English text |
| pl | **untranslated**: all 314 show the English text |
| ro | **untranslated**: all 314 show the English text |
| sr | **untranslated**: all 314 show the English text |
| sr-Latn | **untranslated**: all 314 show the English text |
| uk | **untranslated**: all 314 show the English text |
| zh-Hans | **untranslated**: all 314 show the English text |

## Taken from the mobile catalogue instead

Copied unchanged into `mobile.json` under the catalogue's key (marked "needs review" there for most).

| Desktop use | Catalogue key |
|---|---|
| today.left | `widget.countdown.leftPhrase` |
| today.startsIn | `widget.countdown.inPhrase` |
| nav.language | `settings.language.title` |
| timetable.view.label | `timetable.options.view` |
| absences.empty.off | `onboarding.absences.off` |
| tasks.repeats | `a11y.task.repeats` |
| tasks.subtasks | `a11y.task.subtasks` |
| absences.line.under | `absences.line.used` |
| timetable.turn | `settings.gridLayout.periodsAsRows` |
| error.load | `store.problem.other.title` |
| error.storageUnavailable | `store.problem.other.title` |
| error.storageDamaged | `store.problem.unrecoverable.title` |
| error.invalidArgument | `share.error.failed` |

`today.timeRange` holds only two times and a dash (English: "to"), so it needs no translation and is in none of the lists.

## sk (awaiting review)

| Key | English | Proposed |
|---|---|---|
| `today.header.break` | Break or free period | Prestávka alebo voľná hodina |
| `today.due.none` | Nothing is due today. | Na dnes nič nie je. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) | one: Zobraziť všetky (%lld) / few: Zobraziť všetky (%lld) / many: Zobraziť všetky (%lld) / other: Zobraziť všetky (%lld) |
| `timetable.view.list` | List | Zoznam |
| `absences.empty.none` | No absences in this period. | V tomto období nie sú žiadne absencie. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. | one: %lld absencia sa nesleduje. / few: %lld absencie sa nesledujú. / many: %lld absencie sa nesleduje. / other: %lld absencií sa nesleduje. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. | one: %lld záznam patrí k neskôr zrušenej hodine. / few: %lld záznamy patria k neskôr zrušeným hodinám. / many: %lld záznamu patrí k neskôr zrušeným hodinám. / other: %lld záznamov patrí k neskôr zrušeným hodinám. |
| `error.storageMissing` | The data file is missing. | Dátový súbor chýba. |
| `error.storageInUse` | The data is already open. | Údaje sú už otvorené. |
| `error.storageNewer` | The data was written by a newer version of the app. | Údaje zapísala novšia verzia aplikácie. |
| `error.storageOlderFile` | The data file is older than the last one saved. | Dátový súbor je starší než posledný uložený. |
| `error.searchUnavailable` | Search is not available. | Vyhľadávanie nie je dostupné. |
| `error.notFound` | This item no longer exists. | Táto položka už neexistuje. |
| `nav.workspace` | Workspace | Pracovný priestor |
| `nav.sidebar` | Show or hide the sidebar | Zobraziť alebo skryť bočný panel |
| `nav.details` | Show or hide the details | Zobraziť alebo skryť podrobnosti |
| `nav.detailsPanel` | Details | Podrobnosti |
| `nav.back` | Back | Späť |
| `nav.forward` | Forward | Dopredu |
| `nav.search` | Search or jump to | Hľadať alebo prejsť na |
| `nav.resize` | Sidebar width | Šírka bočného panela |
| `nav.newPage` | New page | Nová stránka |
| `nav.allNotes` | All notes | Všetky poznámky |
| `nav.subjects` | Subjects | Predmety |
| `nav.starred` | Starred | S hviezdičkou |
| `nav.starred.none` | Nothing starred yet | Zatiaľ nič s hviezdičkou |
| `nav.years` | Years | Školské roky |
| `nav.years.none` | Earlier school years | Predošlé školské roky |
| `nav.trash` | Recently deleted | Nedávno odstránené |
| `nav.saved` | Saved locally | Uložené v počítači |
| `nav.window.minimize` | Minimize | Minimalizovať |
| `nav.window.maximize` | Maximize | Maximalizovať |
| `nav.window.restore` | Restore | Obnoviť |
| `settings.title` | Settings | Nastavenia |
| `settings.theme` | Appearance | Vzhľad |
| `settings.theme.system` | System | Podľa systému |
| `settings.theme.light` | Light | Svetlý |
| `settings.theme.dark` | Dark | Tmavý |
| `reminders.title` | Reminders | Pripomienky |
| `reminders.none` | No reminders are planned. | Nie sú naplánované žiadne pripomienky. |
| `reminders.off` | Reminders are off. | Pripomienky sú vypnuté. |
| `reminders.problem` | Reminders cannot be shown now. | Pripomienky sa teraz nedajú zobraziť. |
| `soon.notes` | Notes are the next step. All your pages will be here. | Poznámky sú ďalší krok. Budú tu všetky vaše stránky. |
| `soon.back` | Back to Today | Späť na Dnes |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ | one: %1$lld hodina do %2$@ / few: %1$lld hodiny do %2$@ / many: %1$lld hodiny do %2$@ / other: %1$lld hodín do %2$@ |
| `today.openNotes` | Open notes | Otvoriť poznámky |
| `today.addHomework` | Add homework | Pridať úlohu |
| `today.page.none` | No page yet | Zatiaľ žiadna stránka |
| `today.recent` | Recent pages | Nedávne stránky |
| `today.recent.none` | Pages you write will wait here. | Stránky, ktoré napíšete, budú čakať tu. |
| `today.allTasks` | All tasks | Všetky úlohy |
| `today.steps` | %1$lld of %2$lld done | %1$lld z %2$lld hotové |
| `today.noSubject` | No subject | Bez predmetu |
| `lesson.page` | Page for this lesson | Stránka k tejto hodine |
| `lesson.only` | This lesson only | Len táto hodina |
| `lesson.change` | Change time or room | Zmeniť čas alebo učebňu |
| `lesson.absent` | Mark me absent | Označiť moju absenciu |
| `settings.transparency` | Transparency | Priehľadnosť |
| `settings.transparency.glass` | Glass | Sklo |
| `settings.transparency.solid` | Solid | Bez priehľadnosti |
| `nav.more` | one: %lld more / other: %lld more | one: Ešte %lld / few: Ešte %lld / many: Ešte %lld / other: Ešte %lld |
| `countdown.break` | Break | Prestávka |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ | one: %2$@, zostáva %1$lld minúta, koniec %3$@ / few: %2$@, zostávajú %1$lld minúty, koniec %3$@ / many: %2$@, zostáva %1$lld minúty, koniec %3$@ / other: %2$@, zostáva %1$lld minút, koniec %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ | one: Prestávka, %1$lld minúta, potom %2$@ / few: Prestávka, %1$lld minúty, potom %2$@ / many: Prestávka, %1$lld minúty, potom %2$@ / other: Prestávka, %1$lld minút, potom %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. | Poznámky sú ďalší krok. Potom tu začnete novú stránku. |
| `soon.starred` | Notes are the next step. The pages you star will be here. | Poznámky sú ďalší krok. Budú tu stránky, ktoré označíte hviezdičkou. |
| `soon.years` | Timetables you archive, with their pages, will be here later. | Neskôr tu budú archivované rozvrhy aj s ich stránkami. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. | Hľadanie príde s poznámkami. Nájde stránky, predmety, úlohy aj skúšky. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. | Poznámky sú ďalší krok. Budú tu čakať odstránené stránky. |
| `absences.catchUp` | Catch up | Dobehnúť učivo |
| `edit.cancel` | Cancel | Zrušiť |
| `edit.choose` | Choose | Vyberte |
| `edit.delete` | Delete | Odstrániť |
| `edit.done` | Saved | Uložené |
| `edit.done.task.create` | Task added | Úloha pridaná |
| `edit.done.task.update` | Task changed | Úloha zmenená |
| `edit.done.task.delete` | Task deleted | Úloha odstránená |
| `edit.done.task.complete` | Task completed | Úloha splnená |
| `edit.done.task.reopen` | Task is open again | Úloha je znova otvorená |
| `edit.done.subject.update` | Subject changed | Predmet zmenený |
| `edit.done.lesson.create` | Lesson added | Hodina pridaná |
| `edit.done.dayChange.create` | Changed for this day | Zmenené pre tento deň |
| `edit.done.dayChange.delete` | Back to the usual timetable | Späť podľa rozvrhu |
| `edit.done.absence.mark` | Marked absent | Absencia zapísaná |
| `edit.done.absence.clear` | Absence removed | Absencia zrušená |
| `edit.everyWeek` | Every week | Každý týždeň |
| `edit.failed` | This could not be saved. What you wrote is still here. | Nepodarilo sa uložiť. To, čo ste napísali, tu zostáva. |
| `edit.field.end` | End | Koniec |
| `edit.field.start` | Start | Začiatok |
| `edit.field.time` | Time | Čas |
| `edit.new` | New | Nové |
| `edit.new.kinds` | Choose what is new | Vybrať, čo pridať |
| `edit.now` | Now: %@ | Teraz: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. | Medzitým sa to zmenilo. To, čo ste napísali, tu zostáva; uložte to znova. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. | Medzitým sa to zmenilo. Skúste to znova. |
| `edit.problem.titleMissing` | Write a title. | Napíšte názov. |
| `edit.problem.nameMissing` | Write a name. | Napíšte názov. |
| `edit.problem.subjectMissing` | Choose a subject. | Vyberte predmet. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. | Pre ďalšiu hodinu vyberte predmet. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. | Ďalšia hodina tohto predmetu sa nenašla. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. | Opakovaná úloha potrebuje dátum. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. | Opakovanie sa končí skôr ako termín. |
| `edit.problem.tooManyParts` | There are too many steps. | Krokov je príliš veľa. |
| `edit.problem.endNotAfterStart` | The end must be after the start. | Koniec musí byť po začiatku. |
| `edit.problem.periodMissing` | Choose a period. | Vyberte hodinu. |
| `edit.problem.nothingChanged` | Nothing is different yet. | Zatiaľ sa nič nezmenilo. |
| `edit.problem.notScheduled` | There is no such lesson on this day. | V tento deň taká hodina nie je. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. | Táto hodina je zrušená. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. | Označíte to, keď sa hodina začne. |
| `edit.problem.tooLong` | This is too long. | Toto je príliš dlhé. |
| `edit.problem.invalid` | This is not valid. | Toto nie je platné. |
| `edit.problem.notFound` | This no longer exists. | Toto už neexistuje. |
| `edit.redo` | Redo | Znova |
| `edit.redo.done` | Done again: %@ | Znova urobené: %@ |
| `edit.redo.nothing` | There is nothing to redo. | Nie je čo zopakovať. |
| `edit.refused.invalid` | This is not valid. | Toto nie je platné. |
| `edit.refused.notFound` | This no longer exists. | Toto už neexistuje. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. | Medzitým to bolo odstránené. To, čo ste napísali, tu zostáva. |
| `edit.refused.inUse` | Something else still needs this. | Ešte to potrebuje niečo iné. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. | Jediný rozvrh sa nedá odstrániť. |
| `edit.refused.archived` | This timetable is archived. | Tento rozvrh je archivovaný. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. | V rozvrhu by vznikli chyby, preto sa to neuložilo. |
| `edit.save` | Save | Uložiť |
| `edit.time.other` | Another time | Iný čas |
| `edit.undo` | Undo | Späť |
| `edit.undo.done` | Undone: %@ | Vrátené späť: %@ |
| `edit.undo.nothing` | There is nothing to undo. | Nie je čo vrátiť späť. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. | Odvtedy sa to znova zmenilo, preto sa nič nevrátilo. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ | Vrátené čiastočne. Bez zmeny, lebo sa odvtedy zmenili: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. | Vrátené, ale niečo, na čo odkazuje, už neexistuje. |
| `lesson.cancel` | Cancel this lesson | Zrušiť túto hodinu |
| `lesson.change.edit` | Edit the change | Upraviť zmenu |
| `lesson.change.only` | Only for this day: %@ | Len pre tento deň: %@ |
| `lesson.changedDay` | Changed for this day | Zmenené pre tento deň |
| `lesson.instead` | %1$@ instead of %2$@ | %1$@ namiesto %2$@ |
| `lesson.present` | Remove my absence | Zrušiť moju absenciu |
| `lesson.remove` | Remove this extra lesson | Odstrániť mimoriadnu hodinu |
| `lesson.restore` | Restore this lesson | Obnoviť túto hodinu |
| `lesson.usual` | Back to the usual lesson | Späť na bežnú hodinu |
| `lesson.usually` | usually | zvyčajne |
| `list.filter` | Filter | Filtrovať |
| `list.newestFirst` | Newest first | Od najnovších |
| `list.oldestFirst` | Oldest first | Od najstarších |
| `list.sort` | Sort | Zoradiť |
| `month.next` | Next month | Nasledujúci mesiac |
| `month.previous` | Previous month | Predchádzajúci mesiac |
| `nav.moreActions` | More | Viac |
| `subject.absent` | You were absent | Chýbali ste |
| `subject.atSchool` | At school | V škole |
| `subject.colour` | Colour | Farba |
| `subject.colour.own` | Another colour | Iná farba |
| `subject.colour.red` | Red | Červená |
| `subject.colour.orange` | Orange | Oranžová |
| `subject.colour.yellow` | Yellow | Žltá |
| `subject.colour.green` | Green | Zelená |
| `subject.colour.teal` | Teal | Modrozelená |
| `subject.colour.cyan` | Cyan | Tyrkysová |
| `subject.colour.blue` | Blue | Modrá |
| `subject.colour.indigo` | Indigo | Indigová |
| `subject.colour.purple` | Purple | Fialová |
| `subject.colour.pink` | Pink | Ružová |
| `subject.colour.brown` | Brown | Hnedá |
| `subject.colour.gray` | Grey | Sivá |
| `subject.edit` | Edit subject | Upraviť predmet |
| `subject.emoji` | Emoji | Emodži |
| `subject.homework.none` | No homework is open. | Žiadna otvorená domáca úloha. |
| `subject.layout` | Layout | Rozloženie |
| `subject.layout.preview` | Preview cards | Karty s náhľadom |
| `subject.lessons` | Lessons | Hodiny |
| `subject.lessons.all` | All lessons | Všetky hodiny |
| `subject.lessons.earlier` | Earlier lessons | Staršie hodiny |
| `subject.name` | Name | Názov |
| `subject.pages` | All pages | Všetky stránky |
| `subject.prepare` | Prepare | Pripraviť |
| `subject.short` | Short name | Skratka |
| `tasks.actions` | Actions | Akcie |
| `tasks.add` | Add task | Pridať úlohu |
| `tasks.anyTime` | Any time | Kedykoľvek |
| `tasks.daysLate` | one: %lld day late / other: %lld days late | one: %lld deň po termíne / few: %lld dni po termíne / many: %lld dňa po termíne / other: %lld dní po termíne |
| `tasks.due.choose` | Due | Termín |
| `tasks.due.time` | At a time | O určitom čase |
| `tasks.edit` | Edit task | Upraviť úlohu |
| `tasks.field.title` | Title | Názov |
| `tasks.filter.clear` | Clear filter | Zrušiť filter |
| `tasks.markDone` | Mark done | Označiť ako hotové |
| `tasks.moveOn` | Move to next lesson | Presunúť na ďalšiu hodinu |
| `tasks.new` | New task | Nová úloha |
| `tasks.none` | No tasks match. | Nevyhovuje žiadna úloha. |
| `tasks.search` | Search tasks | Hľadať v úlohách |
| `tasks.setPriority` | Set priority | Nastaviť prioritu |
| `tasks.step` | Step | Krok |
| `tasks.step.add` | Add step | Pridať krok |
| `tasks.step.remove` | Remove step | Odstrániť krok |
| `tasks.steps` | Steps | Kroky |
| `tasks.view.board` | Board | Tabuľa |
| `tasks.view.done` | Done | Hotové |
| `tasks.view.due` | By due date | Podľa termínu |
| `tasks.view.subject` | By subject | Podľa predmetu |
| `timetable.add` | Add lesson | Pridať hodinu |
| `timetable.day.changed` | Changes this day | Zmeny v tento deň |
| `timetable.due` | Due | Termín |
| `timetable.periods` | Periods | Hodiny |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. | Vyberte hodinu a uvidíte jej podrobnosti, alebo deň a prejdete na jeho týždeň. |
| `timetable.sign.onlyWeek` | Only in week %@ | Len v týždni %@ |
| `timetable.sign.tasks` | Homework due | Termín domácej úlohy |
| `timetable.times` | Times | Časy |
| `absences.add` | Add absence | Pridať absenciu |
| `absences.attendance` | Attendance | Dochádzka |
| `absences.bar` | The line on each bar marks your limit. | Čiara na každom pruhu je váš limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. | Dobehnutie učiva nemení vašu dochádzku. |
| `absences.catchUp.title` | Catch up: %@ | Dobehnúť: %@ |
| `absences.choose` | Choose a lesson. | Vyberte hodinu. |
| `absences.counted` | %1$lld missed, %2$lld allowed | vymeškané: %1$lld, povolené: %2$lld |
| `absences.excuse` | Mark lessons as excused | Označiť hodiny ako ospravedlnené |
| `absences.export` | Export for a teacher | Exportovať pre učiteľa |
| `absences.lesson` | Lesson | Hodina |
| `absences.limit` | Your limit | Váš limit |
| `absences.limit.change` | Change | Zmeniť |
| `absences.limit.note` | Schools set different limits. Check yours. | Školy majú rôzne limity. Overte si ten svoj. |
| `absences.missed` | Missed lessons | Vymeškané hodiny |
| `absences.noLessons` | No lesson of this day has begun | V tento deň sa ešte nezačala žiadna hodina |
| `absences.number.missed` | one: missed lesson / other: missed lessons | one: vymeškaná hodina / few: vymeškané hodiny / many: vymeškanej hodiny / other: vymeškaných hodín |
| `absences.number.over` | over the limit | nad limitom |
| `absences.number.reached` | at the limit | na limite |
| `absences.over` | %1$@ is over your limit of %2$lld | %1$@: prekročený limit %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. | Opýtajte sa učiteľa, čo to znamená pre vašu známku. |
| `absences.over.more` | one: and %lld more / other: and %lld more | one: a ešte %lld / few: a ešte %lld / many: a ešte %lld / other: a ešte %lld |
| `absences.sameDay` | Same day | V ten istý deň |
| `absences.state.noLimit` | No limit set | Bez limitu |
| `absences.state.none` | None missed | Nič nevymeškané |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons | one: Nad limit o %lld hodinu / few: Nad limit o %lld hodiny / many: Nad limit o %lld hodiny / other: Nad limit o %lld hodín |
| `absences.state.reached` | At the limit | Na limite |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed | one: Povolená ešte %lld / few: Povolené ešte %lld / many: Povolenej ešte %lld / other: Povolených ešte %lld |
| `edit.done.exam.create` | Exam added | Skúška pridaná |
| `edit.done.exam.update` | Exam changed | Skúška zmenená |
| `edit.done.exam.delete` | Exam deleted | Skúška odstránená |
| `edit.saveAsNew` | Save as new | Uložiť ako nové |
| `exams.add` | Add exam | Pridať skúšku |
| `exams.addGrade` | Add grade | Pridať známku |
| `exams.date` | Date | Dátum |
| `exams.delete` | Delete exam | Odstrániť skúšku |
| `exams.earlier` | Earlier in this subject | Predtým z tohto predmetu |
| `exams.edit` | Edit exam | Upraviť skúšku |
| `exams.filter` | Filter by subject | Filtrovať podľa predmetu |
| `exams.new` | New exam | Nová skúška |
| `exams.open` | Open exam | Otvoriť skúšku |
| `exams.past` | Past | Minulé |
| `exams.plan` | Revision plan | Plán učenia |
| `exams.plan.make` | Plan revision | Naplánovať učenie |
| `exams.plan.none` | No revision planned. | Žiadne naplánované učenie. |
| `exams.reminder` | Set reminder | Nastaviť pripomienku |
| `exams.revision.none` | No revision this week. | Tento týždeň žiadne učenie. |
| `exams.revision.week` | Revision this week | Učenie tento týždeň |
| `exams.soon` | In two weeks | Do dvoch týždňov |
| `exams.topic` | Topic | Téma |
| `exams.topic.add` | Add topic | Pridať tému |
| `exams.topic.remove` | Remove topic | Odstrániť tému |
| `exams.topics.none` | No topics yet | Zatiaľ žiadne témy |
| `grades.average` | Average | Priemer |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages | one: Priemer %lld predmetu / few: Priemer %lld predmetov / many: Priemer %lld predmetu / other: Priemer %lld predmetov |
| `grades.rule.same` | All grades count the same. | Všetky známky majú rovnakú váhu. |
| `grades.rule.weights` | Grades are weighted. | Známky majú rôznu váhu. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. | Stránky na dobehnutie učiva prídu s poznámkami. Táto hodina ju potom bude mať aj s krokmi. |
| `soon.excused` | Absences do not keep yet whether they are excused. | Absencie zatiaľ neuchovávajú, či sú ospravedlnené. |
| `soon.export` | Exporting absences comes later. | Export absencií príde neskôr. |
| `soon.reminder` | Reminders for one exam come later. | Pripomienky pre jednu skúšku prídu neskôr. |
| `soon.topics` | Topics cannot be ticked here yet. | Témy sa tu zatiaľ nedajú odškrtnúť. |
| `absences.limit.from` | Which limit counts | Ktorý limit platí |
| `absences.limit.number` | Lessons that may be missed | Koľko hodín možno vymeškať |
| `absences.limit.own` | A limit of its own | Vlastný limit |
| `absences.limit.usual` | The usual limit | Bežný limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. | Napíšte celé číslo od 0 do 999. |
| `absences.mode` | What is counted together | Čo sa počíta spolu |
| `absences.mode.overall` | All subjects | Všetky predmety |
| `absences.mode.perCourse` | Each subject | Každý predmet |
| `absences.period.kept` | As it is set now | Ako je nastavené teraz |
| `absences.period.own` | From one day to another | Od dňa do dňa |
| `absences.remove` | Remove | Odstrániť |
| `absences.settings` | Absence settings | Nastavenie absencií |
| `absences.track` | Track absences | Sledovať absencie |
| `edit.done.absenceSettings.update` | Absence settings changed | Nastavenie absencií zmenené |
| `edit.done.dayChange.update` | Change edited | Zmena upravená |
| `edit.done.exam.complete` | Exam marked done | Skúška označená ako hotová |
| `edit.done.exam.reopen` | Exam is open again | Skúška je znova otvorená |
| `edit.done.grade.create` | Grade added | Známka pridaná |
| `edit.done.grade.update` | Grade changed | Známka zmenená |
| `edit.done.grade.delete` | Grade deleted | Známka odstránená |
| `edit.done.studyPlan.update` | Revision planned | Učenie naplánované |
| `edit.done.subject.allowance` | Limit changed | Limit zmenený |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. | Napíšte číslo od 0 do 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. | Napíšte váhu od 0,01 do 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. | Koniec nesmie byť pred začiatkom. |
| `exams.over` | Over | Skončila sa |
| `exams.plan.after` | After school | Po škole |
| `exams.plan.count` | Sessions | Počet |
| `exams.plan.daysOff` | On days without lessons | V dňoch bez vyučovania |
| `exams.plan.free` | In free periods | Vo voľných hodinách |
| `exams.plan.latest` | Latest end | Najneskôr do |
| `exams.plan.length` | Length | Dĺžka |
| `exams.plan.noRoom` | There is no free time for revision with these choices. | S týmto výberom nie je na učenie voľný čas. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. | Otvorené učenie k tejto skúške sa nahradí. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. | one: Pre %lld učenie sa nenašiel čas. / few: Pre %lld učenia sa nenašiel čas. / many: Pre %lld učenia sa nenašiel čas. / other: Pre %lld učení sa nenašiel čas. |
| `exams.plan.use` | Use this plan | Použiť tento plán |
| `exams.plan.when` | When | Kedy |
| `grades.edit` | Edit grade | Upraviť známku |
| `grades.value` | Grade | Známka |
| `grades.weightLabel` | Weight | Váha |
| `tasks.open` | Open task | Otvoriť úlohu |
| `tasks.reopen` | Open again | Znova otvoriť |
| `absences.allMarked` | No other lesson to mark | Žiadna ďalšia hodina na označenie |
| `edit.done.lesson.cancelled` | Lesson cancelled | Hodina zrušená |
| `edit.done.lesson.restored` | Lesson restored | Hodina obnovená |
| `edit.done.lesson.extraRemoved` | Extra lesson removed | Mimoriadna hodina odstránená |
| `edit.done.exam.graded` | Grade added, exam marked done | Známka pridaná, skúška označená ako hotová |

## cs (awaiting review)

| Key | English | Proposed |
|---|---|---|
| `today.header.break` | Break or free period | Přestávka nebo volná hodina |
| `today.due.none` | Nothing is due today. | Na dnes nic není. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) | one: Zobrazit všechny (%lld) / few: Zobrazit všechny (%lld) / many: Zobrazit všechny (%lld) / other: Zobrazit všechny (%lld) |
| `timetable.view.list` | List | Seznam |
| `absences.empty.none` | No absences in this period. | V tomto období nejsou žádné absence. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. | one: %lld absence se nesleduje. / few: %lld absence se nesledují. / many: %lld absence se nesleduje. / other: %lld absencí se nesleduje. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. | one: %lld záznam patří k později zrušené hodině. / few: %lld záznamy patří k později zrušeným hodinám. / many: %lld záznamu patří k později zrušeným hodinám. / other: %lld záznamů patří k později zrušeným hodinám. |
| `error.storageMissing` | The data file is missing. | Datový soubor chybí. |
| `error.storageInUse` | The data is already open. | Data jsou už otevřená. |
| `error.storageNewer` | The data was written by a newer version of the app. | Data zapsala novější verze aplikace. |
| `error.storageOlderFile` | The data file is older than the last one saved. | Datový soubor je starší než naposledy uložený. |
| `error.searchUnavailable` | Search is not available. | Vyhledávání není dostupné. |
| `error.notFound` | This item no longer exists. | Tato položka už neexistuje. |
| `nav.workspace` | Workspace | Pracovní prostor |
| `nav.sidebar` | Show or hide the sidebar | Zobrazit nebo skrýt postranní panel |
| `nav.details` | Show or hide the details | Zobrazit nebo skrýt podrobnosti |
| `nav.detailsPanel` | Details | Podrobnosti |
| `nav.back` | Back | Zpět |
| `nav.forward` | Forward | Vpřed |
| `nav.search` | Search or jump to | Hledat nebo přejít na |
| `nav.resize` | Sidebar width | Šířka postranního panelu |
| `nav.newPage` | New page | Nová stránka |
| `nav.allNotes` | All notes | Všechny poznámky |
| `nav.subjects` | Subjects | Předměty |
| `nav.starred` | Starred | S hvězdičkou |
| `nav.starred.none` | Nothing starred yet | Zatím nic s hvězdičkou |
| `nav.years` | Years | Školní roky |
| `nav.years.none` | Earlier school years | Předchozí školní roky |
| `nav.trash` | Recently deleted | Nedávno smazané |
| `nav.saved` | Saved locally | Uloženo v počítači |
| `nav.window.minimize` | Minimize | Minimalizovat |
| `nav.window.maximize` | Maximize | Maximalizovat |
| `nav.window.restore` | Restore | Obnovit |
| `settings.title` | Settings | Nastavení |
| `settings.theme` | Appearance | Vzhled |
| `settings.theme.system` | System | Podle systému |
| `settings.theme.light` | Light | Světlý |
| `settings.theme.dark` | Dark | Tmavý |
| `reminders.title` | Reminders | Připomínky |
| `reminders.none` | No reminders are planned. | Nejsou naplánované žádné připomínky. |
| `reminders.off` | Reminders are off. | Připomínky jsou vypnuté. |
| `reminders.problem` | Reminders cannot be shown now. | Připomínky teď nelze zobrazit. |
| `soon.notes` | Notes are the next step. All your pages will be here. | Poznámky jsou další krok. Budou tu všechny vaše stránky. |
| `soon.back` | Back to Today | Zpět na Dnes |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ | one: %1$lld hodina do %2$@ / few: %1$lld hodiny do %2$@ / many: %1$lld hodiny do %2$@ / other: %1$lld hodin do %2$@ |
| `today.openNotes` | Open notes | Otevřít poznámky |
| `today.addHomework` | Add homework | Přidat úkol |
| `today.page.none` | No page yet | Zatím žádná stránka |
| `today.recent` | Recent pages | Nedávné stránky |
| `today.recent.none` | Pages you write will wait here. | Stránky, které napíšete, budou čekat tady. |
| `today.allTasks` | All tasks | Všechny úkoly |
| `today.steps` | %1$lld of %2$lld done | %1$lld z %2$lld hotovo |
| `today.noSubject` | No subject | Bez předmětu |
| `lesson.page` | Page for this lesson | Stránka k této hodině |
| `lesson.only` | This lesson only | Jen tato hodina |
| `lesson.change` | Change time or room | Změnit čas nebo učebnu |
| `lesson.absent` | Mark me absent | Označit mou absenci |
| `settings.transparency` | Transparency | Průhlednost |
| `settings.transparency.glass` | Glass | Sklo |
| `settings.transparency.solid` | Solid | Bez průhlednosti |
| `nav.more` | one: %lld more / other: %lld more | one: Ještě %lld / few: Ještě %lld / many: Ještě %lld / other: Ještě %lld |
| `countdown.break` | Break | Přestávka |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ | one: %2$@, zbývá %1$lld minuta, konec %3$@ / few: %2$@, zbývají %1$lld minuty, konec %3$@ / many: %2$@, zbývá %1$lld minuty, konec %3$@ / other: %2$@, zbývá %1$lld minut, konec %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ | one: Přestávka, %1$lld minuta, potom %2$@ / few: Přestávka, %1$lld minuty, potom %2$@ / many: Přestávka, %1$lld minuty, potom %2$@ / other: Přestávka, %1$lld minut, potom %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. | Poznámky jsou další krok. Pak tu začnete novou stránku. |
| `soon.starred` | Notes are the next step. The pages you star will be here. | Poznámky jsou další krok. Budou tu stránky, které označíte hvězdičkou. |
| `soon.years` | Timetables you archive, with their pages, will be here later. | Později tu budou archivované rozvrhy i s jejich stránkami. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. | Hledání přijde s poznámkami. Najde stránky, předměty, úkoly i zkoušky. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. | Poznámky jsou další krok. Budou tu čekat smazané stránky. |
| `absences.catchUp` | Catch up | Dohnat učivo |
| `edit.cancel` | Cancel | Zrušit |
| `edit.choose` | Choose | Vyberte |
| `edit.delete` | Delete | Smazat |
| `edit.done` | Saved | Uloženo |
| `edit.done.task.create` | Task added | Úkol přidán |
| `edit.done.task.update` | Task changed | Úkol změněn |
| `edit.done.task.delete` | Task deleted | Úkol smazán |
| `edit.done.task.complete` | Task completed | Úkol splněn |
| `edit.done.task.reopen` | Task is open again | Úkol je znovu otevřený |
| `edit.done.subject.update` | Subject changed | Předmět změněn |
| `edit.done.lesson.create` | Lesson added | Hodina přidána |
| `edit.done.dayChange.create` | Changed for this day | Změněno pro tento den |
| `edit.done.dayChange.delete` | Back to the usual timetable | Zpět podle rozvrhu |
| `edit.done.absence.mark` | Marked absent | Absence zapsána |
| `edit.done.absence.clear` | Absence removed | Absence zrušena |
| `edit.everyWeek` | Every week | Každý týden |
| `edit.failed` | This could not be saved. What you wrote is still here. | Nepodařilo se uložit. Co jste napsali, tu zůstává. |
| `edit.field.end` | End | Konec |
| `edit.field.start` | Start | Začátek |
| `edit.field.time` | Time | Čas |
| `edit.new` | New | Nové |
| `edit.new.kinds` | Choose what is new | Vybrat, co přidat |
| `edit.now` | Now: %@ | Nyní: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. | Mezitím se to změnilo. Co jste napsali, tu zůstává; uložte to znovu. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. | Mezitím se to změnilo. Zkuste to znovu. |
| `edit.problem.titleMissing` | Write a title. | Napište název. |
| `edit.problem.nameMissing` | Write a name. | Napište název. |
| `edit.problem.subjectMissing` | Choose a subject. | Vyberte předmět. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. | Pro další hodinu vyberte předmět. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. | Další hodina tohoto předmětu se nenašla. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. | Opakovaný úkol potřebuje datum. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. | Opakování končí dříve než termín. |
| `edit.problem.tooManyParts` | There are too many steps. | Kroků je příliš mnoho. |
| `edit.problem.endNotAfterStart` | The end must be after the start. | Konec musí být po začátku. |
| `edit.problem.periodMissing` | Choose a period. | Vyberte hodinu. |
| `edit.problem.nothingChanged` | Nothing is different yet. | Zatím se nic nezměnilo. |
| `edit.problem.notScheduled` | There is no such lesson on this day. | V tento den taková hodina není. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. | Tato hodina je zrušená. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. | Označíte to, až hodina začne. |
| `edit.problem.tooLong` | This is too long. | Toto je příliš dlouhé. |
| `edit.problem.invalid` | This is not valid. | Toto není platné. |
| `edit.problem.notFound` | This no longer exists. | Toto už neexistuje. |
| `edit.redo` | Redo | Znovu |
| `edit.redo.done` | Done again: %@ | Znovu provedeno: %@ |
| `edit.redo.nothing` | There is nothing to redo. | Není co zopakovat. |
| `edit.refused.invalid` | This is not valid. | Toto není platné. |
| `edit.refused.notFound` | This no longer exists. | Toto už neexistuje. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. | Mezitím to bylo smazáno. Co jste napsali, tu zůstává. |
| `edit.refused.inUse` | Something else still needs this. | Ještě to potřebuje něco jiného. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. | Jediný rozvrh nelze smazat. |
| `edit.refused.archived` | This timetable is archived. | Tento rozvrh je archivovaný. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. | V rozvrhu by vznikly chyby, proto se to neuložilo. |
| `edit.save` | Save | Uložit |
| `edit.time.other` | Another time | Jiný čas |
| `edit.undo` | Undo | Zpět |
| `edit.undo.done` | Undone: %@ | Vráceno zpět: %@ |
| `edit.undo.nothing` | There is nothing to undo. | Není co vrátit zpět. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. | Od té doby se to znovu změnilo, proto se nic nevrátilo. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ | Vráceno částečně. Beze změny, protože se od té doby změnily: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. | Vráceno, ale něco, na co odkazuje, už neexistuje. |
| `lesson.cancel` | Cancel this lesson | Zrušit tuto hodinu |
| `lesson.change.edit` | Edit the change | Upravit změnu |
| `lesson.change.only` | Only for this day: %@ | Jen pro tento den: %@ |
| `lesson.changedDay` | Changed for this day | Změněno pro tento den |
| `lesson.instead` | %1$@ instead of %2$@ | %1$@ místo %2$@ |
| `lesson.present` | Remove my absence | Zrušit moji absenci |
| `lesson.remove` | Remove this extra lesson | Odstranit mimořádnou hodinu |
| `lesson.restore` | Restore this lesson | Obnovit tuto hodinu |
| `lesson.usual` | Back to the usual lesson | Zpět na běžnou hodinu |
| `lesson.usually` | usually | obvykle |
| `list.filter` | Filter | Filtrovat |
| `list.newestFirst` | Newest first | Od nejnovějších |
| `list.oldestFirst` | Oldest first | Od nejstarších |
| `list.sort` | Sort | Seřadit |
| `month.next` | Next month | Další měsíc |
| `month.previous` | Previous month | Předchozí měsíc |
| `nav.moreActions` | More | Více |
| `subject.absent` | You were absent | Chyběli jste |
| `subject.atSchool` | At school | Ve škole |
| `subject.colour` | Colour | Barva |
| `subject.colour.own` | Another colour | Jiná barva |
| `subject.colour.red` | Red | Červená |
| `subject.colour.orange` | Orange | Oranžová |
| `subject.colour.yellow` | Yellow | Žlutá |
| `subject.colour.green` | Green | Zelená |
| `subject.colour.teal` | Teal | Modrozelená |
| `subject.colour.cyan` | Cyan | Tyrkysová |
| `subject.colour.blue` | Blue | Modrá |
| `subject.colour.indigo` | Indigo | Indigová |
| `subject.colour.purple` | Purple | Fialová |
| `subject.colour.pink` | Pink | Růžová |
| `subject.colour.brown` | Brown | Hnědá |
| `subject.colour.gray` | Grey | Šedá |
| `subject.edit` | Edit subject | Upravit předmět |
| `subject.emoji` | Emoji | Emotikon |
| `subject.homework.none` | No homework is open. | Žádný otevřený domácí úkol. |
| `subject.layout` | Layout | Rozložení |
| `subject.layout.preview` | Preview cards | Karty s náhledem |
| `subject.lessons` | Lessons | Hodiny |
| `subject.lessons.all` | All lessons | Všechny hodiny |
| `subject.lessons.earlier` | Earlier lessons | Starší hodiny |
| `subject.name` | Name | Název |
| `subject.pages` | All pages | Všechny stránky |
| `subject.prepare` | Prepare | Připravit |
| `subject.short` | Short name | Zkratka |
| `tasks.actions` | Actions | Akce |
| `tasks.add` | Add task | Přidat úkol |
| `tasks.anyTime` | Any time | Kdykoli |
| `tasks.daysLate` | one: %lld day late / other: %lld days late | one: %lld den po termínu / few: %lld dny po termínu / many: %lld dne po termínu / other: %lld dní po termínu |
| `tasks.due.choose` | Due | Termín |
| `tasks.due.time` | At a time | V určitý čas |
| `tasks.edit` | Edit task | Upravit úkol |
| `tasks.field.title` | Title | Název |
| `tasks.filter.clear` | Clear filter | Zrušit filtr |
| `tasks.markDone` | Mark done | Označit jako hotové |
| `tasks.moveOn` | Move to next lesson | Přesunout na další hodinu |
| `tasks.new` | New task | Nový úkol |
| `tasks.none` | No tasks match. | Neodpovídá žádný úkol. |
| `tasks.search` | Search tasks | Hledat v úkolech |
| `tasks.setPriority` | Set priority | Nastavit prioritu |
| `tasks.step` | Step | Krok |
| `tasks.step.add` | Add step | Přidat krok |
| `tasks.step.remove` | Remove step | Odstranit krok |
| `tasks.steps` | Steps | Kroky |
| `tasks.view.board` | Board | Tabule |
| `tasks.view.done` | Done | Hotové |
| `tasks.view.due` | By due date | Podle termínu |
| `tasks.view.subject` | By subject | Podle předmětu |
| `timetable.add` | Add lesson | Přidat hodinu |
| `timetable.day.changed` | Changes this day | Změny v tento den |
| `timetable.due` | Due | Termín |
| `timetable.periods` | Periods | Hodiny |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. | Vyberte hodinu a uvidíte její podrobnosti, nebo den a přejdete na jeho týden. |
| `timetable.sign.onlyWeek` | Only in week %@ | Jen v týdnu %@ |
| `timetable.sign.tasks` | Homework due | Termín domácího úkolu |
| `timetable.times` | Times | Časy |
| `absences.add` | Add absence | Přidat absenci |
| `absences.attendance` | Attendance | Docházka |
| `absences.bar` | The line on each bar marks your limit. | Čára na každém pruhu je váš limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. | Dohnání učiva nemění vaši docházku. |
| `absences.catchUp.title` | Catch up: %@ | Dohnat: %@ |
| `absences.choose` | Choose a lesson. | Vyberte hodinu. |
| `absences.counted` | %1$lld missed, %2$lld allowed | zameškáno: %1$lld, povoleno: %2$lld |
| `absences.excuse` | Mark lessons as excused | Označit hodiny jako omluvené |
| `absences.export` | Export for a teacher | Exportovat pro učitele |
| `absences.lesson` | Lesson | Hodina |
| `absences.limit` | Your limit | Váš limit |
| `absences.limit.change` | Change | Změnit |
| `absences.limit.note` | Schools set different limits. Check yours. | Školy mají různé limity. Ověřte si ten svůj. |
| `absences.missed` | Missed lessons | Zameškané hodiny |
| `absences.noLessons` | No lesson of this day has begun | V tento den ještě nezačala žádná hodina |
| `absences.number.missed` | one: missed lesson / other: missed lessons | one: zameškaná hodina / few: zameškané hodiny / many: zameškané hodiny / other: zameškaných hodin |
| `absences.number.over` | over the limit | nad limitem |
| `absences.number.reached` | at the limit | na limitu |
| `absences.over` | %1$@ is over your limit of %2$lld | %1$@: překročený limit %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. | Zeptejte se učitele, co to znamená pro vaši známku. |
| `absences.over.more` | one: and %lld more / other: and %lld more | one: a ještě %lld / few: a ještě %lld / many: a ještě %lld / other: a ještě %lld |
| `absences.sameDay` | Same day | Ve stejný den |
| `absences.state.noLimit` | No limit set | Bez limitu |
| `absences.state.none` | None missed | Nic nezameškáno |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons | one: Nad limit o %lld hodinu / few: Nad limit o %lld hodiny / many: Nad limit o %lld hodiny / other: Nad limit o %lld hodin |
| `absences.state.reached` | At the limit | Na limitu |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed | one: Povolena ještě %lld / few: Povoleny ještě %lld / many: Povoleno ještě %lld / other: Povoleno ještě %lld |
| `edit.done.exam.create` | Exam added | Zkouška přidána |
| `edit.done.exam.update` | Exam changed | Zkouška změněna |
| `edit.done.exam.delete` | Exam deleted | Zkouška smazána |
| `edit.saveAsNew` | Save as new | Uložit jako nové |
| `exams.add` | Add exam | Přidat zkoušku |
| `exams.addGrade` | Add grade | Přidat známku |
| `exams.date` | Date | Datum |
| `exams.delete` | Delete exam | Smazat zkoušku |
| `exams.earlier` | Earlier in this subject | Dříve z tohoto předmětu |
| `exams.edit` | Edit exam | Upravit zkoušku |
| `exams.filter` | Filter by subject | Filtrovat podle předmětu |
| `exams.new` | New exam | Nová zkouška |
| `exams.open` | Open exam | Otevřít zkoušku |
| `exams.past` | Past | Minulé |
| `exams.plan` | Revision plan | Plán učení |
| `exams.plan.make` | Plan revision | Naplánovat učení |
| `exams.plan.none` | No revision planned. | Žádné naplánované učení. |
| `exams.reminder` | Set reminder | Nastavit připomínku |
| `exams.revision.none` | No revision this week. | Tento týden žádné učení. |
| `exams.revision.week` | Revision this week | Učení tento týden |
| `exams.soon` | In two weeks | Do dvou týdnů |
| `exams.topic` | Topic | Téma |
| `exams.topic.add` | Add topic | Přidat téma |
| `exams.topic.remove` | Remove topic | Odstranit téma |
| `exams.topics.none` | No topics yet | Zatím žádná témata |
| `grades.average` | Average | Průměr |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages | one: Průměr %lld předmětu / few: Průměr %lld předmětů / many: Průměr %lld předmětu / other: Průměr %lld předmětů |
| `grades.rule.same` | All grades count the same. | Všechny známky mají stejnou váhu. |
| `grades.rule.weights` | Grades are weighted. | Známky mají různou váhu. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. | Stránky na dohnání učiva přijdou s poznámkami. Tato hodina ji pak bude mít i s kroky. |
| `soon.excused` | Absences do not keep yet whether they are excused. | Absence zatím neuchovávají, zda jsou omluvené. |
| `soon.export` | Exporting absences comes later. | Export absencí přijde později. |
| `soon.reminder` | Reminders for one exam come later. | Připomínky pro jednu zkoušku přijdou později. |
| `soon.topics` | Topics cannot be ticked here yet. | Témata tu zatím nelze odškrtnout. |
| `absences.limit.from` | Which limit counts | Který limit platí |
| `absences.limit.number` | Lessons that may be missed | Kolik hodin lze zameškat |
| `absences.limit.own` | A limit of its own | Vlastní limit |
| `absences.limit.usual` | The usual limit | Obvyklý limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. | Napište celé číslo od 0 do 999. |
| `absences.mode` | What is counted together | Co se počítá dohromady |
| `absences.mode.overall` | All subjects | Všechny předměty |
| `absences.mode.perCourse` | Each subject | Každý předmět |
| `absences.period.kept` | As it is set now | Jak je nastaveno teď |
| `absences.period.own` | From one day to another | Od dne do dne |
| `absences.remove` | Remove | Odstranit |
| `absences.settings` | Absence settings | Nastavení absencí |
| `absences.track` | Track absences | Sledovat absence |
| `edit.done.absenceSettings.update` | Absence settings changed | Nastavení absencí změněno |
| `edit.done.dayChange.update` | Change edited | Změna upravena |
| `edit.done.exam.complete` | Exam marked done | Zkouška označena jako hotová |
| `edit.done.exam.reopen` | Exam is open again | Zkouška je znovu otevřená |
| `edit.done.grade.create` | Grade added | Známka přidána |
| `edit.done.grade.update` | Grade changed | Známka změněna |
| `edit.done.grade.delete` | Grade deleted | Známka smazána |
| `edit.done.studyPlan.update` | Revision planned | Učení naplánováno |
| `edit.done.subject.allowance` | Limit changed | Limit změněn |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. | Napište číslo od 0 do 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. | Napište váhu od 0,01 do 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. | Konec nesmí být před začátkem. |
| `exams.over` | Over | Skončila |
| `exams.plan.after` | After school | Po škole |
| `exams.plan.count` | Sessions | Počet |
| `exams.plan.daysOff` | On days without lessons | Ve dnech bez vyučování |
| `exams.plan.free` | In free periods | Ve volných hodinách |
| `exams.plan.latest` | Latest end | Nejpozději do |
| `exams.plan.length` | Length | Délka |
| `exams.plan.noRoom` | There is no free time for revision with these choices. | S tímto výběrem není na učení volný čas. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. | Otevřené učení k této zkoušce se nahradí. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. | one: Pro %lld učení se nenašel čas. / few: Pro %lld učení se nenašel čas. / many: Pro %lld učení se nenašel čas. / other: Pro %lld učení se nenašel čas. |
| `exams.plan.use` | Use this plan | Použít tento plán |
| `exams.plan.when` | When | Kdy |
| `grades.edit` | Edit grade | Upravit známku |
| `grades.value` | Grade | Známka |
| `grades.weightLabel` | Weight | Váha |
| `tasks.open` | Open task | Otevřít úkol |
| `tasks.reopen` | Open again | Znovu otevřít |
| `absences.allMarked` | No other lesson to mark | Žádná další hodina k označení |
| `edit.done.lesson.cancelled` | Lesson cancelled | Hodina zrušena |
| `edit.done.lesson.restored` | Lesson restored | Hodina obnovena |
| `edit.done.lesson.extraRemoved` | Extra lesson removed | Mimořádná hodina odstraněna |
| `edit.done.exam.graded` | Grade added, exam marked done | Známka přidána, zkouška označena jako hotová |

## de (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## fr (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## hu (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## ja (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## pl (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## ro (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## sr (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## sr-Latn (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## uk (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |

## zh-Hans (untranslated)

| Key | English |
|---|---|
| `today.header.break` | Break or free period |
| `today.due.none` | Nothing is due today. |
| `today.due.all` | one: Show all (%lld) / other: Show all (%lld) |
| `timetable.view.list` | List |
| `absences.empty.none` | No absences in this period. |
| `absences.untracked` | one: %lld absence is not tracked. / other: %lld absences are not tracked. |
| `absences.cancelled` | one: %lld record is for a lesson that was cancelled later. / other: %lld records are for lessons that were cancelled later. |
| `error.storageMissing` | The data file is missing. |
| `error.storageInUse` | The data is already open. |
| `error.storageNewer` | The data was written by a newer version of the app. |
| `error.storageOlderFile` | The data file is older than the last one saved. |
| `error.searchUnavailable` | Search is not available. |
| `error.notFound` | This item no longer exists. |
| `nav.workspace` | Workspace |
| `nav.sidebar` | Show or hide the sidebar |
| `nav.details` | Show or hide the details |
| `nav.detailsPanel` | Details |
| `nav.back` | Back |
| `nav.forward` | Forward |
| `nav.search` | Search or jump to |
| `nav.resize` | Sidebar width |
| `nav.newPage` | New page |
| `nav.allNotes` | All notes |
| `nav.subjects` | Subjects |
| `nav.starred` | Starred |
| `nav.starred.none` | Nothing starred yet |
| `nav.years` | Years |
| `nav.years.none` | Earlier school years |
| `nav.trash` | Recently deleted |
| `nav.saved` | Saved locally |
| `nav.window.minimize` | Minimize |
| `nav.window.maximize` | Maximize |
| `nav.window.restore` | Restore |
| `settings.title` | Settings |
| `settings.theme` | Appearance |
| `settings.theme.system` | System |
| `settings.theme.light` | Light |
| `settings.theme.dark` | Dark |
| `reminders.title` | Reminders |
| `reminders.none` | No reminders are planned. |
| `reminders.off` | Reminders are off. |
| `reminders.problem` | Reminders cannot be shown now. |
| `soon.notes` | Notes are the next step. All your pages will be here. |
| `soon.back` | Back to Today |
| `today.lessons` | one: %1$lld lesson until %2$@ / other: %1$lld lessons until %2$@ |
| `today.openNotes` | Open notes |
| `today.addHomework` | Add homework |
| `today.page.none` | No page yet |
| `today.recent` | Recent pages |
| `today.recent.none` | Pages you write will wait here. |
| `today.allTasks` | All tasks |
| `today.steps` | %1$lld of %2$lld done |
| `today.noSubject` | No subject |
| `lesson.page` | Page for this lesson |
| `lesson.only` | This lesson only |
| `lesson.change` | Change time or room |
| `lesson.absent` | Mark me absent |
| `settings.transparency` | Transparency |
| `settings.transparency.glass` | Glass |
| `settings.transparency.solid` | Solid |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.new` | Notes are the next step. Then you can start a page here. |
| `soon.starred` | Notes are the next step. The pages you star will be here. |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
| `soon.search` | Search comes with notes. It will find pages, subjects, tasks and exams. |
| `soon.trash` | Notes are the next step. Pages you delete will wait here. |
| `absences.catchUp` | Catch up |
| `edit.cancel` | Cancel |
| `edit.choose` | Choose |
| `edit.delete` | Delete |
| `edit.done` | Saved |
| `edit.done.task.create` | Task added |
| `edit.done.task.update` | Task changed |
| `edit.done.task.delete` | Task deleted |
| `edit.done.task.complete` | Task completed |
| `edit.done.task.reopen` | Task is open again |
| `edit.done.subject.update` | Subject changed |
| `edit.done.lesson.create` | Lesson added |
| `edit.done.dayChange.create` | Changed for this day |
| `edit.done.dayChange.delete` | Back to the usual timetable |
| `edit.done.absence.mark` | Marked absent |
| `edit.done.absence.clear` | Absence removed |
| `edit.everyWeek` | Every week |
| `edit.failed` | This could not be saved. What you wrote is still here. |
| `edit.field.end` | End |
| `edit.field.start` | Start |
| `edit.field.time` | Time |
| `edit.new` | New |
| `edit.new.kinds` | Choose what is new |
| `edit.now` | Now: %@ |
| `edit.overtaken` | This was changed meanwhile. What you wrote is still here; save again to keep it. |
| `edit.overtaken.again` | This was changed meanwhile. Try again. |
| `edit.problem.titleMissing` | Write a title. |
| `edit.problem.nameMissing` | Write a name. |
| `edit.problem.subjectMissing` | Choose a subject. |
| `edit.problem.nextLessonNeedsSubject` | For the next lesson, choose a subject. |
| `edit.problem.nextLessonNotFound` | No further lesson of this subject was found. |
| `edit.problem.repeatNeedsDue` | A task that repeats needs a date. |
| `edit.problem.untilBeforeDue` | The task stops repeating before it is due. |
| `edit.problem.tooManyParts` | There are too many steps. |
| `edit.problem.endNotAfterStart` | The end must be after the start. |
| `edit.problem.periodMissing` | Choose a period. |
| `edit.problem.nothingChanged` | Nothing is different yet. |
| `edit.problem.notScheduled` | There is no such lesson on this day. |
| `edit.problem.lessonCancelled` | This lesson is cancelled. |
| `edit.problem.notStarted` | You can mark it once the lesson has started. |
| `edit.problem.tooLong` | This is too long. |
| `edit.problem.invalid` | This is not valid. |
| `edit.problem.notFound` | This no longer exists. |
| `edit.redo` | Redo |
| `edit.redo.done` | Done again: %@ |
| `edit.redo.nothing` | There is nothing to redo. |
| `edit.refused.invalid` | This is not valid. |
| `edit.refused.notFound` | This no longer exists. |
| `edit.refused.deleted` | This was deleted meanwhile. What you wrote is still here. |
| `edit.refused.inUse` | Something else still needs this. |
| `edit.refused.lastTimetable` | The only timetable cannot be deleted. |
| `edit.refused.archived` | This timetable is archived. |
| `edit.refused.rejected` | This would leave the timetable with errors, so it was not saved. |
| `edit.save` | Save |
| `edit.time.other` | Another time |
| `edit.undo` | Undo |
| `edit.undo.done` | Undone: %@ |
| `edit.undo.nothing` | There is nothing to undo. |
| `edit.undo.nothingLeft` | This was changed again since, so nothing was undone. |
| `edit.undo.partly` | Undone in part. Left as they are, because they changed since: %@ |
| `edit.undo.warning` | Undone, but something it refers to no longer exists. |
| `lesson.cancel` | Cancel this lesson |
| `lesson.change.edit` | Edit the change |
| `lesson.change.only` | Only for this day: %@ |
| `lesson.changedDay` | Changed for this day |
| `lesson.instead` | %1$@ instead of %2$@ |
| `lesson.present` | Remove my absence |
| `lesson.remove` | Remove this extra lesson |
| `lesson.restore` | Restore this lesson |
| `lesson.usual` | Back to the usual lesson |
| `lesson.usually` | usually |
| `list.filter` | Filter |
| `list.newestFirst` | Newest first |
| `list.oldestFirst` | Oldest first |
| `list.sort` | Sort |
| `month.next` | Next month |
| `month.previous` | Previous month |
| `nav.moreActions` | More |
| `subject.absent` | You were absent |
| `subject.atSchool` | At school |
| `subject.colour` | Colour |
| `subject.colour.own` | Another colour |
| `subject.colour.red` | Red |
| `subject.colour.orange` | Orange |
| `subject.colour.yellow` | Yellow |
| `subject.colour.green` | Green |
| `subject.colour.teal` | Teal |
| `subject.colour.cyan` | Cyan |
| `subject.colour.blue` | Blue |
| `subject.colour.indigo` | Indigo |
| `subject.colour.purple` | Purple |
| `subject.colour.pink` | Pink |
| `subject.colour.brown` | Brown |
| `subject.colour.gray` | Grey |
| `subject.edit` | Edit subject |
| `subject.emoji` | Emoji |
| `subject.homework.none` | No homework is open. |
| `subject.layout` | Layout |
| `subject.layout.preview` | Preview cards |
| `subject.lessons` | Lessons |
| `subject.lessons.all` | All lessons |
| `subject.lessons.earlier` | Earlier lessons |
| `subject.name` | Name |
| `subject.pages` | All pages |
| `subject.prepare` | Prepare |
| `subject.short` | Short name |
| `tasks.actions` | Actions |
| `tasks.add` | Add task |
| `tasks.anyTime` | Any time |
| `tasks.daysLate` | one: %lld day late / other: %lld days late |
| `tasks.due.choose` | Due |
| `tasks.due.time` | At a time |
| `tasks.edit` | Edit task |
| `tasks.field.title` | Title |
| `tasks.filter.clear` | Clear filter |
| `tasks.markDone` | Mark done |
| `tasks.moveOn` | Move to next lesson |
| `tasks.new` | New task |
| `tasks.none` | No tasks match. |
| `tasks.search` | Search tasks |
| `tasks.setPriority` | Set priority |
| `tasks.step` | Step |
| `tasks.step.add` | Add step |
| `tasks.step.remove` | Remove step |
| `tasks.steps` | Steps |
| `tasks.view.board` | Board |
| `tasks.view.done` | Done |
| `tasks.view.due` | By due date |
| `tasks.view.subject` | By subject |
| `timetable.add` | Add lesson |
| `timetable.day.changed` | Changes this day |
| `timetable.due` | Due |
| `timetable.periods` | Periods |
| `timetable.pick` | Choose a lesson to see its details, or a day to go to its week. |
| `timetable.sign.onlyWeek` | Only in week %@ |
| `timetable.sign.tasks` | Homework due |
| `timetable.times` | Times |
| `absences.add` | Add absence |
| `absences.attendance` | Attendance |
| `absences.bar` | The line on each bar marks your limit. |
| `absences.catchUp.note` | Catching up does not change your attendance. |
| `absences.catchUp.title` | Catch up: %@ |
| `absences.choose` | Choose a lesson. |
| `absences.counted` | %1$lld missed, %2$lld allowed |
| `absences.excuse` | Mark lessons as excused |
| `absences.export` | Export for a teacher |
| `absences.lesson` | Lesson |
| `absences.limit` | Your limit |
| `absences.limit.change` | Change |
| `absences.limit.note` | Schools set different limits. Check yours. |
| `absences.missed` | Missed lessons |
| `absences.noLessons` | No lesson of this day has begun |
| `absences.number.missed` | one: missed lesson / other: missed lessons |
| `absences.number.over` | over the limit |
| `absences.number.reached` | at the limit |
| `absences.over` | %1$@ is over your limit of %2$lld |
| `absences.over.ask` | Ask your teacher what this means for your grade. |
| `absences.over.more` | one: and %lld more / other: and %lld more |
| `absences.sameDay` | Same day |
| `absences.state.noLimit` | No limit set |
| `absences.state.none` | None missed |
| `absences.state.over` | one: Over by %lld lesson / other: Over by %lld lessons |
| `absences.state.reached` | At the limit |
| `absences.state.under` | one: %lld more allowed / other: %lld more allowed |
| `edit.done.exam.create` | Exam added |
| `edit.done.exam.update` | Exam changed |
| `edit.done.exam.delete` | Exam deleted |
| `edit.saveAsNew` | Save as new |
| `exams.add` | Add exam |
| `exams.addGrade` | Add grade |
| `exams.date` | Date |
| `exams.delete` | Delete exam |
| `exams.earlier` | Earlier in this subject |
| `exams.edit` | Edit exam |
| `exams.filter` | Filter by subject |
| `exams.new` | New exam |
| `exams.open` | Open exam |
| `exams.past` | Past |
| `exams.plan` | Revision plan |
| `exams.plan.make` | Plan revision |
| `exams.plan.none` | No revision planned. |
| `exams.reminder` | Set reminder |
| `exams.revision.none` | No revision this week. |
| `exams.revision.week` | Revision this week |
| `exams.soon` | In two weeks |
| `exams.topic` | Topic |
| `exams.topic.add` | Add topic |
| `exams.topic.remove` | Remove topic |
| `exams.topics.none` | No topics yet |
| `grades.average` | Average |
| `grades.meanOf` | one: Mean of %lld subject average / other: Mean of %lld subject averages |
| `grades.rule.same` | All grades count the same. |
| `grades.rule.weights` | Grades are weighted. |
| `soon.catchUp` | Catch-up pages come with notes. This lesson will then have one with its steps. |
| `soon.excused` | Absences do not keep yet whether they are excused. |
| `soon.export` | Exporting absences comes later. |
| `soon.reminder` | Reminders for one exam come later. |
| `soon.topics` | Topics cannot be ticked here yet. |
| `absences.limit.from` | Which limit counts |
| `absences.limit.number` | Lessons that may be missed |
| `absences.limit.own` | A limit of its own |
| `absences.limit.usual` | The usual limit |
| `absences.limit.wrong` | Write a whole number from 0 to 999. |
| `absences.mode` | What is counted together |
| `absences.mode.overall` | All subjects |
| `absences.mode.perCourse` | Each subject |
| `absences.period.kept` | As it is set now |
| `absences.period.own` | From one day to another |
| `absences.remove` | Remove |
| `absences.settings` | Absence settings |
| `absences.track` | Track absences |
| `edit.done.absenceSettings.update` | Absence settings changed |
| `edit.done.dayChange.update` | Change edited |
| `edit.done.exam.complete` | Exam marked done |
| `edit.done.exam.reopen` | Exam is open again |
| `edit.done.grade.create` | Grade added |
| `edit.done.grade.update` | Grade changed |
| `edit.done.grade.delete` | Grade deleted |
| `edit.done.studyPlan.update` | Revision planned |
| `edit.done.subject.allowance` | Limit changed |
| `edit.problem.gradeInvalid` | Write a number from 0 to 1000. |
| `edit.problem.weightInvalid` | Write a weight from 0.01 to 100. |
| `edit.problem.rangeEmpty` | The end must not be before the start. |
| `exams.over` | Over |
| `exams.plan.after` | After school |
| `exams.plan.count` | Sessions |
| `exams.plan.daysOff` | On days without lessons |
| `exams.plan.free` | In free periods |
| `exams.plan.latest` | Latest end |
| `exams.plan.length` | Length |
| `exams.plan.noRoom` | There is no free time for revision with these choices. |
| `exams.plan.replaces` | Open sessions of this exam are replaced. |
| `exams.plan.unplaced` | one: %lld session found no free time. / other: %lld sessions found no free time. |
| `exams.plan.use` | Use this plan |
| `exams.plan.when` | When |
| `grades.edit` | Edit grade |
| `grades.value` | Grade |
| `grades.weightLabel` | Weight |
| `tasks.open` | Open task |
| `tasks.reopen` | Open again |
| `absences.allMarked` | No other lesson to mark |
| `edit.done.lesson.cancelled` | Lesson cancelled |
| `edit.done.lesson.restored` | Lesson restored |
| `edit.done.lesson.extraRemoved` | Extra lesson removed |
| `edit.done.exam.graded` | Grade added, exam marked done |
