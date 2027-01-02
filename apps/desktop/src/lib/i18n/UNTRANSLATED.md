# Desktop-only interface texts

1077 texts have no equivalent in the mobile string catalogue. Source of truth: `desktop.json` (`untranslated` and `review` list the languages).

| Language | State |
|---|---|
| en | source |
| sk | proposed, awaiting the owner's review |
| cs | proposed, awaiting the owner's review; 667 texts of the note editor, the pages, media, Markdown, tables, formulas, embeds, the cue column, the exports, spell-check, page links, backlinks, the palette, credits and the calendar import show the English text |
| de | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| fr | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| hu | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| ja | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| pl | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| ro | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| sr | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| sr-Latn | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| uk | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |
| zh-Hans | 2 proposed, awaiting review; **untranslated**: the other 1072 show the English text |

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
| edit.problem.creditsInvalid | `editor.subject.issue.badCredits` |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. | Odpoveď sa stratila. Ak si niečo pridával alebo menil, možno je to už hotové: skontroluj to skôr, než to skúsiš znova. |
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
| `settings.animations` | Animations | Animácie |
| `settings.animations.default` | Default | Predvolené |
| `settings.animations.faster` | Faster | Rýchlejšie |
| `settings.animations.none` | None | Žiadne |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. | Ako rýchlo sa striedajú stránky. Voľba Žiadne vypne všetky animácie. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. | Váš systém žiada menej pohybu, preto sú animácie vypnuté. |
| `nav.more` | one: %lld more / other: %lld more | one: Ešte %lld / few: Ešte %lld / many: Ešte %lld / other: Ešte %lld |
| `countdown.break` | Break | Prestávka |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ | one: %2$@, zostáva %1$lld minúta, koniec %3$@ / few: %2$@, zostávajú %1$lld minúty, koniec %3$@ / many: %2$@, zostáva %1$lld minúty, koniec %3$@ / other: %2$@, zostáva %1$lld minút, koniec %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ | one: Prestávka, %1$lld minúta, potom %2$@ / few: Prestávka, %1$lld minúty, potom %2$@ / many: Prestávka, %1$lld minúty, potom %2$@ / other: Prestávka, %1$lld minút, potom %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. | Neskôr tu budú archivované rozvrhy aj s ich stránkami. |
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
| `settings.updates` | Updates | Aktualizácie |
| `updates.foot.available` | Update available | Nová verzia |
| `updates.foot.downloading` | Downloading | Sťahuje sa |
| `updates.foot.ready` | Update ready | Nová verzia čaká |
| `updates.foot.scheduled` | Installs later | Inštalácia neskôr |
| `updates.foot.preparing` | Preparing the update | Pripravuje sa |
| `updates.foot.offline` | Waiting for internet | Čaká na internet |
| `updates.foot.failed` | Update failed | Neaktualizované |
| `updates.foot.verification` | Not installed | Nenainštalované |
| `updates.foot.diskSpace` | Low disk space | Málo miesta |
| `updates.foot.manual` | Update by hand | Ručná inštalácia |
| `updates.foot.needed` | Update needed | Aktualizujte |
| `updates.head.available` | Tabula %@ is available | Tabula %@ je dostupná |
| `updates.head.downloading` | Downloading Tabula %@ | Sťahuje sa Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready | Tabula %@ je pripravená |
| `updates.head.offline` | No connection | Bez pripojenia |
| `updates.head.download` | The download stopped | Sťahovanie sa zastavilo |
| `updates.head.check` | Tabula could not check for updates | Aktualizácie sa nepodarilo vyhľadať |
| `updates.head.clock` | Check the date of this computer | Skontrolujte dátum v tomto počítači |
| `updates.head.verification` | The update could not be verified | Aktualizáciu sa nepodarilo overiť |
| `updates.head.diskSpace` | Not enough disk space | Na disku nie je dosť miesta |
| `updates.head.installer` | The update didn’t work | Aktualizácia sa nepodarila |
| `updates.head.blocked` | Your security software stopped the update | Aktualizáciu zastavil bezpečnostný program |
| `updates.head.needed` | Tabula %@ closes a security problem | Tabula %@ opravuje bezpečnostný problém |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. | Nainštaluje sa, keď Tabulu ukončíte, alebo neskôr, keď je jej okno zavreté. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. | Aktualizácia čaká. Tabula to skúsi znova sama, keď budete online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. | Aktualizácia čaká. Skontrolujte ju znova, kedy chcete. |
| `updates.text.kept` | You still have version %@ and can keep working. | Stále máte verziu %@ a môžete pracovať ďalej. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. | Tabula nemohla potvrdiť, že súbor je pravý, preto ho nenainštalovala. Nič sa nezmenilo. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. | Aktualizácia potrebuje %1$@. Na tomto disku je voľných %2$@. |
| `updates.text.lost` | Nothing was lost. | Nič sa nestratilo. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. | Tabula ešte niečo dokončuje. Skúste to o chvíľu znova. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. | %@. Vaše poznámky zostanú otvorené a najprv sa uložia. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. | Tabula nemôže zapisovať do priečinka, v ktorom je nainštalovaná. |
| `updates.text.administrator` | Start Tabula normally to update. | Ak chcete aktualizovať, spustite Tabulu bežným spôsobom. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. | Aktualizácia zlyhala dvakrát, preto to Tabula už neskúša. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. | Táto verzia už nevie potvrdiť, že aktualizácia je pravá. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. | Každá aktualizácia má podpis, ktorý vieme vytvoriť iba my. Podpis tohto súboru nesedel: cestou sa poškodil alebo ho niekto zmenil. Súbor bol odstránený. |
| `updates.size.of` | %1$@ of %2$@ | %1$@ z %2$@ |
| `updates.saved` | Your notes are saved first. | Vaše poznámky sa najprv uložia. |
| `updates.working` | You can keep working | Môžete pracovať ďalej |
| `updates.link.all` | All changes | Všetky zmeny |
| `updates.link.means` | What this means | Čo to znamená |
| `updates.link.fixed` | What was fixed | Čo sa opravilo |
| `updates.do.close` | Close | Zavrieť |
| `updates.do.later` | Later | Neskôr |
| `updates.do.download` | Download | Stiahnuť |
| `updates.do.restart` | Restart to update | Reštartovať a aktualizovať |
| `updates.do.restartNow` | Restart now | Reštartovať teraz |
| `updates.do.tryNow` | Try now | Skúsiť teraz |
| `updates.do.retry` | Retry | Skúsiť znova |
| `updates.do.tryAgain` | Try again | Skúsiť znova |
| `updates.do.downloadAgain` | Download again | Stiahnuť znova |
| `updates.do.page` | Download page | Stránka na stiahnutie |
| `updates.do.now` | Update now | Aktualizovať teraz |
| `updates.do.check` | Check for updates | Vyhľadať aktualizácie |
| `updates.banner` | Security update needed. | Treba bezpečnostnú aktualizáciu. |
| `updates.banner.name` | Security update | Bezpečnostná aktualizácia |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. | Verzia %@ opravuje bezpečnostný problém. Čítať a písať môžete ako zvyčajne, ale online funkcie sú vypnuté, kým neaktualizujete. |
| `updates.banner.offline` | The update needs the internet once. | Aktualizácia potrebuje raz internet. |
| `updates.done` | Updated to %@ | Aktualizované na %@ |
| `updates.done.closed` | Updated to %@ while the window was closed | Aktualizované na %@, kým bolo okno zavreté |
| `updates.news` | What’s new | Čo je nové |
| `updates.news.text` | Changes in %@ and earlier versions | Zmeny vo verzii %@ a starších |
| `updates.news.none` | No changes are listed yet. | Zatiaľ tu nie sú žiadne zmeny. |
| `updates.line.checking` | Checking for updates | Vyhľadávajú sa aktualizácie |
| `updates.line.current` | You are up to date, checked a minute ago | Máte najnovšiu verziu, kontrola pred minútou |
| `updates.line.current.at` | You are up to date, checked %@ | Máte najnovšiu verziu, kontrola %@ |
| `updates.line.last` | Last checked %@ | Posledná kontrola %@ |
| `updates.line.never` | Not checked yet | Zatiaľ bez kontroly |
| `updates.line.noNews` | No news since %@ | Žiadne správy od %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ | Verzia %1$@ je dostupná, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ | Sťahuje sa, %1$@ z %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. | Táto kópia Tabuly sa neaktualizuje sama. |
| `updates.moment` | %1$@ at %2$@ | %1$@ o %2$@ |
| `updates.daily` | Look for updates once a day | Raz za deň hľadať aktualizácie |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. | GitHub vidí vašu internetovú adresu. Žiadne meno, žiadny účet, nič o vašich poznámkach. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. | Bez toho vás Tabula nemôže upozorniť na bezpečnostné problémy. Stále môžete kontrolovať ručne. |
| `updates.automatic` | Install updates automatically | Inštalovať aktualizácie automaticky |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. | Sťahuje sa na pozadí. Nainštaluje sa pri ukončení alebo neskôr, keď je okno zavreté. Tabula sa nikdy nereštartuje, kým ju používate. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. | Tabula vám povie o aktualizácii a počká, kým ju stiahnete. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. | Ak to chcete použiť, zapnite „Raz za deň hľadať aktualizácie“. |
| `updates.channel` | Channel | Kanál |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. | Beta dostáva novinky prvá a môže mať chyby. Ak sa vrátite na Stabilný, táto verzia vám zostane, kým ju Stabilný nedobehne. |
| `updates.channel.stable` | Stable | Stabilný |
| `updates.channel.beta` | Beta | Beta verzia |
| `updates.unsaved` | Save what you were writing? | Uložiť, čo ste písali? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. | Tabula sa musí na chvíľu zavrieť, aby sa aktualizovala. |
| `updates.unsaved.discard` | Don’t save | Neuložiť |
| `updates.unsaved.keep` | Keep editing | Upravovať ďalej |
| `updates.head.preparing` | Preparing the update | Pripravuje sa aktualizácia |
| `updates.head.manual` | Update by hand | Aktualizujte ručne |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. | Toto pripojenie môže byť spoplatnené, preto Tabula čaká na vás. |
| `editor.toolbar` | Formatting | Formátovanie |
| `editor.text` | Text of the page | Text stránky |
| `editor.title` | Title | Názov |
| `editor.untitled` | Untitled | Bez názvu |
| `editor.location` | Location | Umiestnenie |
| `editor.hint` | Type / for homework, tables and more | Napíš / pre úlohu, tabuľku a ďalšie |
| `editor.soon` | Not in this version yet | V tejto verzii ešte nie je |
| `editor.save.saved` | Saved | Uložené |
| `editor.save.saving` | Saving… | Ukladá sa… |
| `editor.save.failed` | Not saved. Tabula keeps trying. | Neuložené. Tabula to skúša znova. |
| `editor.save.over` | Not saved | Neuložené |
| `editor.star` | Add star | Pridať hviezdičku |
| `editor.unstar` | Remove star | Odobrať hviezdičku |
| `editor.homework` | Make homework | Vytvoriť úlohu |
| `editor.homework.line` | %1$@, due %2$@ | %1$@, termín: %2$@ |
| `editor.homework.open` | Open task | Otvoriť úlohu |
| `editor.homework.gone` | Deleted task | Vymazaná úloha |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. | Blok je vymazaný. Úloha zostáva v Úlohách. |
| `editor.link` | Link | Odkaz |
| `editor.link.address` | Web or email address | Webová alebo e-mailová adresa |
| `editor.link.remove` | Remove link | Odstrániť odkaz |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. | Odkaz môže viesť len na zabezpečenú webovú adresu (https) alebo e-mail. |
| `editor.link.long` | This address is too long to be stored. | Táto adresa je príliš dlhá na uloženie. |
| `editor.link.open` | Open | Otvoriť |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. | Toto je na jedno vloženie priveľa: najviac 20 000 riadkov alebo 6 MB. Zostalo to v schránke, takže to môžeš vložiť po menších častiach. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. | Táto tabuľka je na jedno vloženie priveľká: najviac 5 000 buniek. Zostala v schránke, takže môžeš skopírovať jej časť. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. | Jedna časť je na vloženie priveľká alebo tu nemôže byť. Zostalo to v schránke. |
| `editor.block.embedBlock` | Website | Webová stránka |
| `editor.embed.video` | Video | Video |
| `editor.embed.open` | Opens in your browser | Otvorí sa v prehliadači |
| `editor.embed.broken` | This link can't be shown | Tento odkaz sa nedá zobraziť |
| `editor.embed.copy` | Copy | Kopírovať |
| `editor.embed.unopened` | The link could not be opened in your browser. | Odkaz sa nepodarilo otvoriť v prehliadači. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. | Vkladá sa dlhý text. O chvíľu môžeš písať ďalej. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. | Tvoju poslednú zmenu sa nepodarilo uložiť a ďalší pokus nepomôže. Skopíruj si, čo ešte potrebuješ, kým budeš pokračovať. |
| `editor.locked.discard` | Open the stored version | Otvoriť uloženú verziu |
| `editor.quit` | Not everything is saved | Nie všetko je uložené |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. | Posledné zmeny týchto poznámok sa nepodarilo uložiť. Ak teraz skončíš, stratia sa. |
| `editor.quit.stay` | Keep Tabula open | Nechať Tabulu otvorenú |
| `editor.quit.anyway` | Quit anyway | Napriek tomu skončiť |
| `editor.formula.source` | Formula in LaTeX | Vzorec v zápise LaTeX |
| `editor.formula.inline` | In the line of text | V riadku textu |
| `editor.formula.empty` | Write a formula first. | Najprv napíš vzorec. |
| `editor.formula.structures` | Formula pieces | Časti vzorca |
| `editor.formula.symbols` | Symbols | Symboly |
| `editor.formula.fraction` | Fraction | Zlomok |
| `editor.formula.power` | Power | Mocnina |
| `editor.formula.index` | Index | Dolný index |
| `editor.formula.sqrt` | Square root | Druhá odmocnina |
| `editor.formula.root` | n-th root | n-tá odmocnina |
| `editor.formula.brackets` | Brackets | Zátvorky |
| `editor.formula.sum` | Sum | Suma |
| `editor.formula.integral` | Integral | Integrál |
| `editor.formula.limit` | Limit | Limita |
| `editor.formula.vector` | Vector | Vektor |
| `editor.formula.matrix` | Matrix 2 × 2 | Matica 2 × 2 |
| `editor.formula.chemistry` | Chemistry | Chémia |
| `editor.formula.preview` | Preview | Náhľad |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. | Tento vzorec sa ešte nedá zobraziť. Skontroluj, či sú všetky zátvorky uzavreté. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. | Tab skočí do ďalších zložených zátvoriek, Shift+Tab do predošlých. |
| `editor.formula.view` | How to write the formula | Ako písať vzorec |
| `editor.formula.visual` | Visual | Vizuálne |
| `editor.formula.field` | Formula, as it will look | Vzorec tak, ako bude vyzerať |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. | `/` urobí zlomok, `^` mocninu, `_` dolný index. `Tab` prejde do ďalšieho poľa, šípky sa pohybujú po vzorci. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. | Tento vzorec sa dá upraviť len ako LaTeX. Nič sa v ňom nezmenilo. |
| `editor.formula.unfit` | The note cannot show this formula yet. | Poznámka zatiaľ nevie tento vzorec zobraziť. |
| `editor.formula.long` | The formula is too long. Split it into two. | Vzorec je príliš dlhý. Rozdeľ ho na dva. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. | Nevložené: obsahuje príkazy, ktoré vo vzorci nie sú povolené. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. | Nevložené: vo vzorci je príliš veľa častí vnorených do seba. |
| `editor.formula.group.basic` | Basic | Základné |
| `editor.formula.group.greek` | Greek | Grécke |
| `editor.formula.group.sets` | Sets | Množiny |
| `editor.formula.group.arrows` | Arrows | Šípky |
| `editor.formula.group.geometry` | Geometry | Geometria |
| `editor.formula.symbol.plusMinus` | Plus or minus | Plus mínus |
| `editor.formula.symbol.times` | Times | Krát |
| `editor.formula.symbol.divide` | Divided by | Delené |
| `editor.formula.symbol.dot` | Dot | Bodka (krát) |
| `editor.formula.symbol.notEqual` | Not equal | Nerovná sa |
| `editor.formula.symbol.atMost` | Less than or equal | Menšie alebo rovné |
| `editor.formula.symbol.atLeast` | Greater than or equal | Väčšie alebo rovné |
| `editor.formula.symbol.approximately` | Approximately equal | Približne sa rovná |
| `editor.formula.symbol.infinity` | Infinity | Nekonečno |
| `editor.formula.symbol.degree` | Degree | Stupeň |
| `editor.formula.symbol.percent` | Percent | Percento |
| `editor.formula.symbol.in` | Element of | Patrí |
| `editor.formula.symbol.notIn` | Not an element of | Nepatrí |
| `editor.formula.symbol.subset` | Subset | Vlastná podmnožina |
| `editor.formula.symbol.subsetEqual` | Subset or equal | Podmnožina |
| `editor.formula.symbol.union` | Union | Zjednotenie |
| `editor.formula.symbol.intersection` | Intersection | Prienik |
| `editor.formula.symbol.setMinus` | Set difference | Rozdiel množín |
| `editor.formula.symbol.emptySet` | Empty set | Prázdna množina |
| `editor.formula.symbol.naturals` | Natural numbers | Prirodzené čísla |
| `editor.formula.symbol.integers` | Integers | Celé čísla |
| `editor.formula.symbol.rationals` | Rational numbers | Racionálne čísla |
| `editor.formula.symbol.reals` | Real numbers | Reálne čísla |
| `editor.formula.symbol.forAll` | For all | Pre všetky |
| `editor.formula.symbol.exists` | There exists | Existuje |
| `editor.formula.symbol.to` | Arrow to the right | Šípka doprava |
| `editor.formula.symbol.from` | Arrow to the left | Šípka doľava |
| `editor.formula.symbol.both` | Arrow both ways | Obojstranná šípka |
| `editor.formula.symbol.implies` | Implies | Vyplýva |
| `editor.formula.symbol.iff` | If and only if | Práve vtedy, keď |
| `editor.formula.symbol.mapsTo` | Maps to | Zobrazí sa na |
| `editor.formula.symbol.equilibrium` | Equilibrium | Rovnováha |
| `editor.formula.symbol.angle` | Angle | Uhol |
| `editor.formula.symbol.triangle` | Triangle | Trojuholník |
| `editor.formula.symbol.perpendicular` | Perpendicular | Kolmé |
| `editor.formula.symbol.parallel` | Parallel | Rovnobežné |
| `editor.formula.symbol.congruent` | Congruent | Zhodné |
| `editor.formula.symbol.similar` | Similar | Podobné |
| `editor.style` | Text style | Štýl textu |
| `editor.style.mixed` | Mixed | Rôzne |
| `editor.lists` | List | Zoznam |
| `editor.indent` | Indent | Zväčšiť odsadenie |
| `editor.outdent` | Outdent | Zmenšiť odsadenie |
| `editor.align.left` | Align left | Zarovnať vľavo |
| `editor.align.center` | Centre | Zarovnať na stred |
| `editor.align.right` | Align right | Zarovnať vpravo |
| `editor.mark.bold` | Bold | Tučné |
| `editor.mark.italic` | Italic | Kurzíva |
| `editor.mark.underline` | Underline | Podčiarknuté |
| `editor.mark.strike` | Strikethrough | Prečiarknuté |
| `editor.mark.code` | Inline code | Kód v riadku |
| `editor.mark.superscript` | Superscript | Horný index |
| `editor.mark.subscript` | Subscript | Dolný index |
| `editor.mark.clear` | Clear formatting | Vymazať formátovanie |
| `editor.colour.text` | Text colour | Farba textu |
| `editor.colour.highlight` | Highlight | Zvýraznenie |
| `editor.colour.none` | None | Žiadna |
| `editor.colour.red` | Red | Červená |
| `editor.colour.orange` | Orange | Oranžová |
| `editor.colour.yellow` | Yellow | Žltá |
| `editor.colour.green` | Green | Zelená |
| `editor.colour.blue` | Blue | Modrá |
| `editor.colour.purple` | Purple | Fialová |
| `editor.colour.gray` | Grey | Sivá |
| `editor.kind.homework` | Homework | Domáca úloha |
| `editor.kind.exam` | Exam | Skúška |
| `editor.kind.flashcards` | Flashcards | Kartičky |
| `editor.kind.heading1` | Heading 1 | Nadpis 1 |
| `editor.kind.heading2` | Heading 2 | Nadpis 2 |
| `editor.kind.heading3` | Heading 3 | Nadpis 3 |
| `editor.kind.bullets` | Bulleted list | Odrážky |
| `editor.kind.numbers` | Numbered list | Číslovaný zoznam |
| `editor.kind.checklist` | Checklist | Kontrolný zoznam |
| `editor.kind.quote` | Quote | Citát |
| `editor.kind.callout` | Callout | Poznámka v rámčeku |
| `editor.kind.toggle` | Toggle | Rozbaľovací text |
| `editor.kind.code` | Code | Kód |
| `editor.kind.table` | Table | Tabuľka |
| `editor.kind.formula` | Formula | Vzorec |
| `editor.kind.image` | Picture | Obrázok |
| `editor.kind.file` | File | Súbor |
| `editor.kind.divider` | Divider | Oddeľovač |
| `editor.hint.homework` | A task due next lesson | Úloha na ďalšiu hodinu |
| `editor.hint.exam` | Link this page to an exam | Prepojiť stránku so skúškou |
| `editor.hint.flashcards` | Questions to revise from | Otázky na opakovanie |
| `editor.hint.text` | A plain paragraph | Obyčajný odsek |
| `editor.hint.heading1` | Large section title | Veľký nadpis časti |
| `editor.hint.heading2` | Smaller section title | Menší nadpis časti |
| `editor.hint.heading3` | Smallest section title | Najmenší nadpis časti |
| `editor.hint.bullets` | Simple points | Jednoduché body |
| `editor.hint.numbers` | Steps in order | Kroky v poradí |
| `editor.hint.checklist` | Points to tick off | Body na odškrtnutie |
| `editor.hint.quote` | Somebody else's words | Cudzie slová |
| `editor.hint.callout` | A note that stands out | Poznámka, ktorá vynikne |
| `editor.hint.toggle` | Text that folds away | Text, ktorý sa dá zbaliť |
| `editor.hint.code` | Lines of a program | Riadky programu |
| `editor.hint.table` | Rows and columns | Riadky a stĺpce |
| `editor.hint.formula` | Maths or chemistry in LaTeX | Matematika alebo chémia v zápise LaTeX |
| `editor.hint.image` | A picture from this computer | Obrázok z tohto počítača |
| `editor.hint.file` | Any file from this computer | Ľubovoľný súbor z tohto počítača |
| `editor.hint.divider` | A line between parts | Čiara medzi časťami |
| `editor.group.school` | School | Škola |
| `editor.group.blocks` | Blocks | Bloky |
| `editor.group.media` | Media and data | Médiá a dáta |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. | Zobrazí sa aj v Úlohách a pri hodine. |
| `editor.slash` | Insert a block | Vložiť blok |
| `editor.slash.none` | No block called “%@” | Žiadny blok „%@“ |
| `editor.slash.move` | ↑↓ Move | ↑↓ Pohyb |
| `editor.slash.insert` | Enter Insert | Enter Vložiť |
| `editor.slash.close` | Esc Close | Esc Zavrieť |
| `editor.handle.add` | Add a block below | Pridať blok pod |
| `editor.handle.menu` | Move the block or open its menu | Presunúť blok alebo otvoriť jeho ponuku |
| `editor.menu` | Block | Blok |
| `editor.menu.turnInto` | Turn into | Zmeniť na |
| `editor.menu.colour` | Colour | Farba |
| `editor.menu.callout` | Kind of callout | Druh poznámky |
| `editor.menu.language` | Language | Jazyk |
| `editor.menu.flashcard` | Make flashcard | Vytvoriť kartičku |
| `editor.menu.above` | Insert block above | Vložiť blok nad |
| `editor.menu.below` | Insert block below | Vložiť blok pod |
| `editor.menu.up` | Move up | Posunúť vyššie |
| `editor.menu.down` | Move down | Posunúť nižšie |
| `editor.menu.link` | Copy link to block | Kopírovať odkaz na blok |
| `editor.menu.duplicate` | Duplicate | Duplikovať |
| `editor.menu.page` | Move to another page | Presunúť na inú stránku |
| `editor.menu.delete` | Delete | Vymazať |
| `editor.language.none` | Plain text | Obyčajný text |
| `editor.callout.note` | Note | Poznámka |
| `editor.callout.definition` | Definition | Definícia |
| `editor.callout.formula` | Formula | Vzorec |
| `editor.callout.exam-tip` | Exam tip | Tip na skúšku |
| `editor.callout.warning` | Warning | Pozor |
| `editor.toggle.open` | Unfold | Rozbaliť |
| `editor.toggle.close` | Fold | Zbaliť |
| `editor.tab.insert` | Insert | Vložiť |
| `editor.tab.format` | Format | Formát |
| `editor.tab.style` | Style | Štýl |
| `editor.insert.hint` | Click an item, or press Enter on it | Klikni na položku alebo na nej stlač Enter |
| `editor.paper` | Paper | Papier |
| `editor.paper.plain` | Plain | Obyčajný |
| `editor.paper.cream` | Cream | Krémový |
| `editor.paper.tint` | Subject tint | Farba predmetu |
| `editor.paper.dark` | Dark | Tmavý |
| `editor.width` | Page width | Šírka stránky |
| `editor.width.reading` | Reading width | Šírka na čítanie |
| `editor.width.full` | Full width | Celá šírka |
| `editor.info.lesson` | Lesson | Hodina |
| `editor.info.homework` | Homework from this page | Úlohy z tejto stránky |
| `editor.info.outline` | On this page | Na tejto stránke |
| `editor.info.outline.none` | No headings yet. | Zatiaľ žiadne nadpisy. |
| `editor.info.linked` | Linked from | Odkazujú sem |
| `editor.info.linked.none` | No page links here yet. | Zatiaľ sem neodkazuje žiadna stránka. |
| `editor.focus` | Focus mode | Režim sústredenia |
| `editor.table.menu` | Table menu | Ponuka tabuľky |
| `editor.table.row` | Row %lld | Riadok %lld |
| `editor.table.column` | Column %lld | Stĺpec %lld |
| `editor.table.rowMenu` | Row | Riadok |
| `editor.table.columnMenu` | Column | Stĺpec |
| `editor.table.headerRow` | Header row | Riadok s hlavičkou |
| `editor.table.headerColumn` | Header column | Stĺpec s hlavičkou |
| `editor.table.rowColour` | Row colour | Farba riadka |
| `editor.table.columnColour` | Column colour | Farba stĺpca |
| `editor.table.cellColour` | Cell colour | Farba buniek |
| `editor.table.tableColour` | Table colour | Farba tabuľky |
| `editor.table.headerColour` | Header row colour | Farba riadka s hlavičkou |
| `editor.table.rowAbove` | Insert row above | Vložiť riadok nad |
| `editor.table.rowBelow` | Insert row below | Vložiť riadok pod |
| `editor.table.columnLeft` | Insert column left | Vložiť stĺpec vľavo |
| `editor.table.columnRight` | Insert column right | Vložiť stĺpec vpravo |
| `editor.table.duplicateRow` | Duplicate row | Duplikovať riadok |
| `editor.table.duplicateColumn` | Duplicate column | Duplikovať stĺpec |
| `editor.table.width` | Column width | Šírka stĺpca |
| `editor.table.widthOf` | Width of column %lld | Šírka stĺpca %lld |
| `editor.table.equal` | Equal widths | Rovnaké šírky |
| `editor.table.merge` | Merge cells | Zlúčiť bunky |
| `editor.table.split` | Split cell | Rozdeliť bunku |
| `editor.table.clear` | Clear cells | Vymazať obsah buniek |
| `editor.table.selectRow` | Select row | Vybrať riadok |
| `editor.table.selectColumn` | Select column | Vybrať stĺpec |
| `editor.table.selectTable` | Select table | Vybrať tabuľku |
| `editor.table.deleteRow` | Delete row | Odstrániť riadok |
| `editor.table.deleteColumn` | Delete column | Odstrániť stĺpec |
| `editor.table.block` | Table as a block | Tabuľka ako blok |
| `editor.table.delete` | Delete table | Odstrániť tabuľku |
| `editor.table.why.merge` | Select at least two cells. | Vyberte aspoň dve bunky. |
| `editor.table.why.split` | Only a merged cell can be split. | Rozdeliť sa dá len zlúčená bunka. |
| `editor.table.why.crossed` | A merged cell reaches out of it. | Zlúčená bunka z neho presahuje. |
| `editor.why.code` | Not in a code block. | V bloku kódu sa to nedá. |
| `editor.why.toggle` | Not in the title of a toggle. | V nadpise rozbaľovacieho textu sa to nedá. |
| `editor.why.table` | Not inside a table. | V tabuľke sa to nedá. |
| `editor.why.cells` | Not on several cells at once. | Na viacerých bunkách naraz sa to nedá. |
| `editor.why.block` | Not on this block. | Na tomto bloku sa to nedá. |
| `editor.why.list` | Only in a list, when there is a level to go to. | Len v zozname, keď je kam posunúť. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. | Obrázky a súbory sa do poznámky zatiaľ nedajú uložiť. |
| `editor.why.undo` | Nothing to undo in this note. | V tejto poznámke nie je čo vrátiť. |
| `editor.why.redo` | Nothing to redo in this note. | V tejto poznámke nie je čo zopakovať. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. | Táto stránka bola upravená v novšej verzii. Aktualizuj Tabulu, aby sa tu dala upravovať. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. | Časť tejto stránky sa nedala prečítať. Zobrazuje sa, čo sa dá; nič sa nedá zmeniť. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. | Táto stránka prišla zvonka a ešte nie je skontrolovaná. Dá sa čítať. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. | Časť tejto stránky ešte neprišla. Bude sa dať upravovať, keď dorazí. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. | Táto stránka je medzi nedávno vymazanými. Obnov ju, ak ju chceš upravovať. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. | Táto stránka sa už nedá meniť. Skopíruj si, čo si napísal naposledy, kým ju opustíš. |
| `editor.locked.leaving` | Tabula is about to restart for an update. | Tabula sa o chvíľu reštartuje kvôli aktualizácii. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. | Obsah tejto stránky do seba nezapadá, preto sa teraz nedá meniť. Nič sa nestratilo. |
| `editor.recovered` | Recovered text | Obnovený text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. | Toto bolo napísané na jednom zariadení, kým sa blok na druhom presúval alebo spájal. |
| `editor.recovered.incomplete` | May be incomplete | Môže byť neúplné |
| `editor.recovered.insert` | Insert | Vložiť |
| `editor.recovered.dismiss` | Dismiss | Zahodiť |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. | Vložilo sa všetko okrem kresby. Táto verzia Tabuly kresby kopírovať nevie. Originál zostal nezmenený. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. | Vložilo sa všetko okrem kresby. Táto verzia Tabuly nevie presunúť kresbu do inej poznámky. Ak ju chceš späť, vráť zmenu v prvej poznámke alebo otvor jej históriu. |
| `editor.file.missing` | This file is not here yet. | Tento súbor tu zatiaľ nie je. |
| `editor.file.elsewhere` | The file is not on this computer. | Súbor nie je v tomto počítači. |
| `editor.file.failed` | The file could not be read. | Súbor sa nedal prečítať. |
| `editor.file.again` | Try again | Skúsiť znova |
| `editor.block.newer` | Made with a newer version | Vytvorené v novšej verzii |
| `editor.block.unknown` | This block needs a newer version of Tabula | Tento blok potrebuje novšiu verziu Tabuly |
| `editor.block.taskItem` | To-do | Úloha na odškrtnutie |
| `editor.block.homeworkBlock` | Homework | Domáca úloha |
| `editor.block.image` | Picture | Obrázok |
| `editor.block.fileAttachment` | File | Súbor |
| `editor.block.pageBreak` | Page break | Zlom strany |
| `editor.block.cueBlock` | Question and notes | Otázka a poznámky |
| `editor.block.examLink` | Exam | Skúška |
| `editor.block.flashcardBlock` | Flashcard | Kartička |
| `editor.block.quizBlock` | Quiz | Kvíz |
| `editor.block.mindMapBlock` | Mind map | Myšlienková mapa |
| `editor.block.aiPageBlock` | Learning page | Učebná stránka |
| `editor.block.audioBlock` | Audio | Zvuk |
| `editor.block.recordingBlock` | Lesson recording | Záznam hodiny |
| `editor.block.documentBlock` | Document | Dokument |
| `editor.block.inkBlock` | Drawing | Kresba |
| `editor.block.lessonChip` | Lesson | Hodina |
| `editor.block.pageChip` | Page link | Odkaz na stránku |
| `pages.actions` | Actions for %@ | Akcie pre %@ |
| `pages.rename` | Rename | Premenovať |
| `pages.subpage` | New subpage | Nová podstránka |
| `pages.move` | Move to… | Presunúť do… |
| `pages.move.confirm` | Move | Presunúť |
| `pages.move.subject` | Subject | Predmet |
| `pages.move.parent` | Under page | Pod stránku |
| `pages.move.top` | None (top level) | Žiadnu (najvyššia úroveň) |
| `pages.trash` | Move to Recently deleted | Presunúť do Nedávno odstránených |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. | Poznámka ešte nie je uložená. Nič sa nezmenilo. |
| `pages.sort` | Sort by | Zoradiť podľa |
| `pages.sort.updated` | Updated | Upravené |
| `pages.sort.created` | Created | Vytvorené |
| `pages.sort.title` | Title | Názov |
| `pages.sort.reverse` | Reverse the order | Obrátiť poradie |
| `pages.restore` | Restore | Obnoviť |
| `pages.purge` | Delete permanently | Odstrániť natrvalo |
| `pages.purged` | Deleted permanently | Odstránené natrvalo |
| `pages.purge.title` | Delete “%@” permanently? | Odstrániť „%@“ natrvalo? |
| `pages.purge.text` | This cannot be undone. | Toto sa nedá vrátiť späť. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. | one: Spolu s ňou sa odstráni %lld podstránka. / few: Spolu s ňou sa odstránia %lld podstránky. / many: Spolu s ňou sa odstráni %lld podstránok. / other: Spolu s ňou sa odstráni %lld podstránok. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. | one: Ešte ju obsahuje %lld skoršia záloha. / few: Ešte ju obsahujú %lld skoršie zálohy. / many: Ešte ju obsahuje %lld skorších záloh. / other: Ešte ju obsahuje %lld skorších záloh. |
| `pages.purge.refused` | This page was kept. It could not be deleted. | Stránka zostala. Nedala sa odstrániť. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. | Stránka už nie je v Nedávno odstránených, preto zostala. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. | Stránky sa po 30 dňoch odstránia natrvalo, okrem tých, ktoré majú súbor s neuloženými zmenami. |
| `pages.trash.none` | Nothing was deleted lately. | V poslednom čase sa nič neodstránilo. |
| `pages.trash.deleted` | Deleted %@ | Odstránené %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages | one: %lld podstránka / few: %lld podstránky / many: %lld podstránok / other: %lld podstránok |
| `pages.refused` | The page could not be changed. | Stránku sa nepodarilo zmeniť. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. | Stránka je v Nedávno odstránených. Najprv ju obnovte. |
| `pages.refused.circle` | A page cannot go below itself. | Stránka nemôže byť pod sebou samou. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. | Stránky možno vnoriť najviac do 32 úrovní. |
| `pages.refused.textTooLong` | The name is too long. | Názov je príliš dlhý. |
| `pages.search.title` | Search | Hľadať |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. | Napíšte slovo z poznámky, úlohy, skúšky alebo predmetu. |
| `pages.search.busy` | Searching… | Hľadám… |
| `pages.search.none` | Nothing found for “%@”. | Pre „%@“ sa nič nenašlo. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. | Niektoré zmeny sa ešte indexujú, niečo môže chýbať. |
| `pages.search.count` | one: %lld result / other: %lld results | one: %lld výsledok / few: %lld výsledky / many: %lld výsledkov / other: %lld výsledkov |
| `pages.search.all` | Show all results for “%@” | Všetky výsledky pre „%@“ |
| `edit.done.page.create` | Page created | Stránka vytvorená |
| `edit.done.page.rename` | Page renamed | Stránka premenovaná |
| `edit.done.page.move` | Page moved | Stránka presunutá |
| `edit.done.page.star` | Page starred | Stránka pridaná medzi obľúbené |
| `edit.done.page.unstar` | Star removed | Odobraté z obľúbených |
| `edit.done.page.delete` | Moved to Recently deleted | Presunuté do Nedávno odstránených |
| `edit.done.page.restore` | Page restored | Stránka obnovená |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. | Súbor „%@“ ste zmenili v inom programe a novú verziu ste si neponechali. Ak túto stránku natrvalo odstránite, odstránia sa aj vaše zmeny. |
| `media.picture` | Picture: %@ | Obrázok: %@ |
| `media.picture.none` | Picture without a description | Obrázok bez opisu |
| `media.group.file` | File: %@ | Súbor: %@ |
| `media.group.sound` | Sound: %@ | Zvuk: %@ |
| `media.bar` | Picture | Obrázok |
| `media.describe` | Describe | Opísať |
| `media.describe.title` | Describe this picture | Opíšte tento obrázok |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. | Prečíta ho čítačka obrazovky. V poznámke sa nezobrazuje. |
| `media.caption` | Caption | Popisok |
| `media.caption.add` | Add a caption | Pridajte popisok |
| `media.align.left` | Align left | Zarovnať vľavo |
| `media.align.center` | Align centre | Zarovnať na stred |
| `media.align.right` | Align right | Zarovnať vpravo |
| `media.width` | Width | Šírka |
| `media.size` | Size | Veľkosť |
| `media.size.quarter` | Quarter | Štvrtina |
| `media.size.half` | Half | Polovica |
| `media.size.three` | Three quarters | Tri štvrtiny |
| `media.size.full` | Full width | Celá šírka |
| `media.size.natural` | Natural size | Pôvodná veľkosť |
| `media.replace` | Replace | Nahradiť |
| `media.replace.kind` | This is not a picture the page can show. | Toto nie je obrázok, ktorý sa dá na stránke zobraziť. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). | Tento obrázok je na zobrazenie na stránke príliš veľký (viac ako 100 megapixelov alebo 200 MB). |
| `media.save` | Save a copy | Uložiť kópiu |
| `media.saved` | Copy saved | Kópia je uložená |
| `media.more` | More | Ďalšie |
| `media.remove` | Remove | Odstrániť |
| `media.larger` | Show larger | Zväčšiť |
| `media.larger.title` | Larger picture | Zväčšený obrázok |
| `media.close` | Close | Zavrieť |
| `media.other` | Open in another program | Otvoriť v inom programe |
| `media.folder` | Show in folder | Zobraziť v priečinku |
| `media.open` | Open | Otvoriť |
| `media.wait` | Waiting for sync | Čaká na synchronizáciu |
| `media.wait.picture` | This picture is still on another computer. | Tento obrázok je ešte na inom počítači. |
| `media.wait.reason` | This file is still on another computer. | Tento súbor je ešte na inom počítači. |
| `media.wait.size` | Waiting for sync, %@ | Čaká na synchronizáciu, %@ |
| `media.broken` | This picture can’t be shown | Tento obrázok sa nedá zobraziť |
| `media.broken.line` | The file is still in your note. | Súbor je stále v poznámke. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). | Na zobrazenie na stránke je príliš veľký (%@ megapixelov). |
| `media.toolarge.size` | Too large to show in the page (%@). | Na zobrazenie na stránke je príliš veľký (%@). |
| `media.copying` | Copying, %1$@ of %2$@ | Kopíruje sa, %1$@ z %2$@ |
| `media.waiting` | Waiting | Čaká |
| `media.cancel` | Cancel copying | Zrušiť kopírovanie |
| `media.dismiss` | Dismiss | Zavrieť |
| `media.copied` | Copied | Skopírované |
| `media.failed` | That did not work. Try again. | Nepodarilo sa. Skúste to znova. |
| `media.lands.picture` | Picture lands here | Obrázok bude tu |
| `media.lands.file` | File lands here | Súbor bude tu |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here | one: %lld súbor bude tu / few: %lld súbory budú tu / many: %lld súboru bude tu / other: %lld súborov bude tu |
| `media.play` | Play | Prehrať |
| `media.pause` | Pause | Pozastaviť |
| `media.position` | Position | Pozícia |
| `media.mute` | Mute | Stlmiť |
| `media.unmute` | Unmute | Zapnúť zvuk |
| `media.fullscreen` | Full screen | Celá obrazovka |
| `media.speed` | Speed | Rýchlosť |
| `media.changed` | Changed in another program. | Zmenené v inom programe. |
| `media.keep` | Keep the new version | Ponechať novú verziu |
| `media.discard` | Discard | Zahodiť |
| `media.discard.title` | Discard the changes to “%1$@”? | Zahodiť zmeny v súbore „%1$@“? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. | Čo sa zmenilo v inom programe, sa vymaže. Nedá sa to vrátiť. |
| `media.lost` | Not put into the note: %1$@ | Do poznámky sa nevložilo: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. | Zmeny boli zahodené. Ostatné súbory, ktoré ste uložili do toho istého priečinka, tam zostali: %@. |
| `media.kind.picture` | %@ picture | Obrázok %@ |
| `media.kind.sound` | %@ sound | Zvuk %@ |
| `media.kind.video` | %@ video | Video %@ |
| `media.kind.archive` | %@ archive | Archív %@ |
| `media.kind.document` | %@ document | Dokument %@ |
| `media.kind.slides` | %@ presentation | Prezentácia %@ |
| `media.kind.sheet` | %@ spreadsheet | Tabuľka %@ |
| `media.kind.program` | %@ program | Program %@ |
| `media.kind.text` | %@ text | Text %@ |
| `media.kind.file` | %@ file | Súbor %@ |
| `media.kind.none` | File | Súbor |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. | %@. Súbor môže mať najviac 2 GB. Skráťte ho alebo vložte odkaz naň. |
| `media.refused.tooLarge` | A file can have at most 2 GB. | Súbor môže mať najviac 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. | Súbor je prázdny, nie je čo uložiť. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. | Toto je priečinok. Presuňte sem súbory, ktoré sú v ňom. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. | Toto je priečinok. Presuňte sem súbory, ktoré sú v ňom. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. | V počítači nie je dosť miesta. Nič sa neskopírovalo. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. | Súbor sa nedá prečítať. Možno už neexistuje alebo ho drží iný program. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. | Iný program zmenil súbor počas kopírovania. Skúste to znova. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. | Kopírovanie sa zastavilo. Skúste to znova. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. | Kopírovanie sa zastavilo. Skúste to znova. |
| `media.refused.malformed` | The copying was stopped. Try again. | Kopírovanie sa zastavilo. Skúste to znova. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. | Priveľa súborov naraz. Počkajte a skúste to znova. |
| `media.refused.pageMissing` | This page is gone. | Táto stránka už neexistuje. |
| `media.refused.pageDeleted` | This page is in Recently deleted. | Táto stránka je v Nedávno vymazaných. |
| `media.refused.notANote` | Files can be added to notes only. | Súbory sa dajú pridávať len do poznámok. |
| `media.refused.notFound` | This file is no longer here. | Tento súbor tu už nie je. |
| `media.refused.fileMissing` | This file is not on this computer. | Tento súbor nie je v tomto počítači. |
| `media.refused.fileDamaged` | This file is damaged. | Tento súbor je poškodený. |
| `media.refused.notOpenable` | Update Tabula to open this. | Na otvorenie aktualizujte Tabulu. |
| `media.refused.nothingNew` | There is no new version. | Nová verzia neexistuje. |
| `media.refused.inUse` | The file is open in another program. Close it there first. | Súbor je otvorený v inom programe. Najprv ho tam zavrite. |
| `media.refused.busy` | A dialog is open already. | Dialógové okno je už otvorené. |
| `media.refused.notAvailable` | That is not possible here. | Tu to nie je možné. |
| `formats.export` | Export as Markdown | Exportovať ako Markdown |
| `formats.import` | Import Markdown file | Importovať súbor Markdown |
| `formats.saved` | Saved as %@. | Uložené ako %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. | Uložené. Formát %@ nezachoval: %@. |
| `formats.lost.look` | colours and layout | farby a rozloženie |
| `formats.lost.school` | links to homework, exams and lessons | odkazy na úlohy, skúšky a hodiny |
| `formats.lost.blocks` | special blocks | špeciálne bloky |
| `formats.lost.files` | files that are not on this computer | súbory, ktoré nie sú v tomto počítači |
| `formats.export.failed` | The note could not be exported. | Poznámku sa nepodarilo exportovať. |
| `formats.refused.large` | This file is too large for one note. | Tento súbor je na jednu poznámku príliš veľký. |
| `formats.refused.table` | A table in this file has too many cells. | Tabuľka v tomto súbore má príliš veľa buniek. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. | Tento súbor má príliš hlboko vnorené zoznamy alebo citácie. |
| `formats.refused.binary` | This file is not readable text. | Tento súbor nie je čitateľný text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. | Súbor sa nepodarilo importovať. Nič sa nepridalo. |
| `formats.due` | (due %@) | (termín %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. | Režim sústredenia. Ukončíte ho klávesom Esc. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables | vzorce, zvýraznenie a obrázky v zložitých tabuľkách |
| `formats.lost.empty` | empty lines | prázdne riadky |
| `formats.lost.ai` | which text was made by AI | informáciu, ktorý text vytvorila AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. | Importované. Blok s nastaveniami na začiatku súboru sme vynechali. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. | Tento súbor je príliš zložitý na prečítanie. Nič sa nepridalo. |
| `formats.reading` | Reading the file… | Číta sa súbor… |
| `formats.exportAs` | Export as… | Exportovať ako… |
| `formats.export.as` | Export as %@ | Exportovať ako %@ |
| `formats.name.text` | Plain text | Čistý text |
| `formats.name.web` | Web page | Webová stránka |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) | vzorce ako rovnice (sú zapísané v LaTeXe) |
| `formats.lost.attached` | the content of files (only their names) | obsah súborov (len ich názvy) |
| `formats.exporting` | Exporting… | Exportuje sa… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. | Súbor sa nepodarilo nahradiť. Zatvorte ho v druhom programe a skúste to znova. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). | Poznámka je s obrázkami na export príliš veľká (viac ako 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. | Disk súbor neprijal. Skontrolujte voľné miesto a priečinok a skúste to znova. |
| `formats.lost.links` | addresses that do not start with https (their words stay) | adresy, ktoré nezačínajú https (text zostal) |
| `pages.group.notes` | Notes | Poznámky |
| `pages.group.commands` | Commands | Príkazy |
| `pages.column.name` | Name | Názov |
| `pages.trash.left` | one: %lld day left / other: %lld days left | one: zostáva %lld deň / few: zostávajú %lld dni / many: zostáva %lld dní / other: zostáva %lld dní |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. | Ešte neodstránené: v súbore „%@“ máte neuložené zmeny. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. | Súbor „%@“ je otvorený v inom programe. Zavrite ho a potom odstráňte stránku. |
| `pages.purge.show` | Show in folder | Zobraziť v priečinku |
| `editor.kind.embed` | Website or video | Web alebo video |
| `editor.hint.embed` | A page or an online video in the note | Stránka alebo online video v poznámke |
| `editor.embed.offer` | What to do with this link | Čo s týmto odkazom |
| `editor.embed.as.page` | Embed | Vložiť |
| `editor.embed.as.page.text` | The page itself, in your note | Samotná stránka v tvojej poznámke |
| `editor.embed.as.card` | Link card | Karta odkazu |
| `editor.embed.as.card.text` | Its title and address | Jej názov a adresa |
| `editor.embed.as.link` | Plain link | Obyčajný odkaz |
| `editor.embed.as.link.text` | Keep the text as it is | Text zostane, ako je |
| `editor.embed.choose` | ↓ Choose | ↓ Vybrať |
| `editor.embed.keep` | Esc Keep the link | Esc Nechať odkaz |
| `editor.embed.address` | Address of a website or video | Adresa webu alebo videa |
| `editor.embed.hint` | Nothing is loaded before you choose. | Kým si nevyberieš, nič sa nenačíta. |
| `editor.embed.wrong` | This is not the address of a website. | Toto nie je adresa webu. |
| `editor.embed.checking` | Checking… | Overuje sa… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. | Táto stránka sa nedá zobraziť v inej aplikácii, preto je tu karta odkazu. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. | Túto stránku sa nepodarilo overiť, preto je tu karta odkazu. |
| `editor.embed.local` | Pages in your own network open only in the browser. | Stránky vo vlastnej sieti sa otvárajú len v prehliadači. |
| `editor.embed.untitled` | The page has no title that Tabula could read. | Názov stránky sa nepodarilo zistiť. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. | Táto stránka si stále brala klávesnicu, preto ju Tabula zavrela. |
| `editor.embed.offline` | You're offline | Si offline |
| `editor.embed.load` | Load | Načítať |
| `editor.embed.browser` | Open in browser | Otvoriť v prehliadači |
| `editor.embed.asCard` | Show as card | Zobraziť ako kartu |
| `editor.embed.asPage` | Show as page | Zobraziť ako stránku |
| `editor.embed.more` | More | Viac |
| `editor.embed.address.copy` | Copy address | Kopírovať adresu |
| `editor.embed.refresh` | Refresh title | Obnoviť názov |
| `editor.embed.smaller` | Smaller | Nižšie |
| `editor.embed.larger` | Larger | Vyššie |
| `editor.embed.auto` | Automatic height | Automatická výška |
| `editor.embed.height` | Height of the page | Výška stránky |
| `editor.embed.inside` | You're in the page. | Si v stránke. |
| `editor.embed.way` | Tab past its end to leave. | Von sa dostaneš klávesom Tab za jej koniec. |
| `editor.embed.way.other` | Or switch to another window and back. | Alebo prepni na iné okno a späť. |
| `editor.embed.leave` | Leave | Odísť |
| `editor.embed.wants` | This page wants to open %@ | Táto stránka chce otvoriť %@ |
| `editor.embed.allow` | Open | Otvoriť |
| `editor.embed.deny` | Not now | Teraz nie |
| `editor.embed.drop` | Drops land beside this page | Pustené veci pristanú vedľa stránky |
| `editor.embed.drop.text` | The website never gets your file. | Web tvoj súbor nikdy nedostane. |
| `settings.embeds` | Load embedded pages only when I click them | Vložené stránky načítať, až keď na ne kliknem |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. | Stránka v poznámke sa spojí so svojím webom, keď ju poznámka zobrazí, ako v prehliadači. Tvoju poznámku web nevidí. |
| `spell.title` | Spell-check | Kontrola pravopisu |
| `spell.about` | Dictionaries and your own words | Slovníky a tvoje vlastné slová |
| `spell.switch` | Mark misspelt words in notes | Označovať preklepy v poznámkach |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. | Kontrola beží v tomto počítači. Tvoje poznámky ho neopustia. |
| `spell.packs` | Dictionaries | Slovníky |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. | Táto verzia Tabuly ešte nevie sťahovať slovníky. |
| `spell.others` | No dictionary yet: %@ | Zatiaľ bez slovníka: %@ |
| `spell.pack.offered` | Not installed, %@ | Nenainštalovaný, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ | Sťahuje sa, %@ z %@ |
| `spell.pack.ready` | Installed, %@. Works offline. | Nainštalovaný, %@. Funguje aj bez internetu. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. | Tento slovník je poškodený a nepoužíva sa. |
| `spell.error.offline` | Not downloaded: no internet connection. | Nestiahol sa: chýba pripojenie na internet. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. | Nestiahol sa: server neodpovedal tak, ako má. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. | Nestiahol sa: súbor prišiel poškodený, preto sa zahodil. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. | Nestiahol sa: na disku nie je dosť miesta. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. | Nestiahol sa: do jeho priečinka sa nedá zapisovať. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. | Nestiahol sa: v Tabule sa niečo pokazilo. |
| `spell.download` | Download (%@) | Stiahnuť (%@) |
| `spell.update` | Update (%@) | Aktualizovať (%@) |
| `spell.remove` | Remove | Odstrániť |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. | Slovník sa už nepoužíva, ale jeho súbory sa nepodarilo vymazať. |
| `spell.source` | where it comes from | odkiaľ pochádza |
| `spell.own` | Your own words | Tvoje vlastné slová |
| `spell.own.none` | Words that you add from a note are listed here. | Tu nájdeš slová, ktoré pridáš z poznámky. |
| `spell.own.remove` | Remove %@ | Odstrániť %@ |
| `spell.wait` | Looking for suggestions… | Hľadám návrhy… |
| `spell.none` | No suggestions | Žiadne návrhy |
| `spell.add` | Add to dictionary | Pridať do slovníka |
| `spell.ignore` | Ignore for now | Zatiaľ ignorovať |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. | Preklepy sa neoznačujú. Chýba slovník: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. | Preklepy sa čoskoro označia. Sťahuje sa slovník: %@. |
| `spell.line.off` | Spell-check is switched off. | Kontrola pravopisu je vypnutá. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. | Kontrola pravopisu zatiaľ nie je dostupná pre jazyk: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. | Preklepy sa neoznačujú. Poškodený slovník: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. | Kontrola pravopisu počká, kým znova spustíš Tabulu. Jazyk: %@. |
| `spell.line.noWorker` | Spell-check could not start. | Kontrolu pravopisu sa nepodarilo spustiť. |
| `spell.settings` | Spell-check settings | Nastavenia pravopisu |
| `spell.dismiss` | Don't show this again | Už nezobrazovať |
| `edit.done.word.add` | Word added to your dictionary | Slovo je v tvojom slovníku |
| `edit.done.word.remove` | Word removed from your dictionary | Slovo už nie je v tvojom slovníku |
| `spell.language` | Language | Jazyk |
| `spell.language.second` | Second language | Druhý jazyk |
| `spell.language.none` | No spell-check | Bez kontroly pravopisu |
| `spell.language.noSecond` | No second language | Bez druhého jazyka |
| `spell.language.lacks` | %@ (no dictionary) | %@ (bez slovníka) |
| `edit.done.page.languages` | Language of the note changed | Jazyk poznámky sa zmenil |
| `formats.print` | Print… | Tlačiť… |
| `formats.print.failed` | The print window could not be opened. | Okno tlače sa nepodarilo otvoriť. |
| `formats.preparing` | Preparing the pages… | Pripravujú sa strany… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. | V okne tlače vyber „Uložiť ako PDF“. |
| `formats.paper` | Paper and margins | Papier a okraje |
| `formats.paper.open` | Paper and margins… | Papier a okraje… |
| `formats.paper.size` | Paper size | Veľkosť papiera |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) | Letter (8,5 × 11 palcov) |
| `formats.paper.margin` | Margins | Okraje |
| `formats.paper.margin.normal` | Normal | Normálne |
| `formats.paper.margin.narrow` | Narrow | Úzke |
| `formats.paper.margin.wide` | Wide | Široké |
| `formats.lost.folding` | folding (everything is shown open) | skladanie (všetko je rozbalené) |
| `formats.lost.live` | live websites and videos (their address is printed) | živé webové stránky a videá (je tu ich adresa) |
| `formats.lost.small` | full-size formulas (the longest are very small) | veľkosť vzorcov (najdlhšie sú veľmi malé) |
| `calendar.import` | Import a calendar file… | Importovať súbor kalendára… |
| `calendar.title` | Import a calendar file | Import súboru kalendára |
| `calendar.defaultName` | Imported timetable | Importovaný rozvrh |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. | Z týchto hodín vznikne nový rozvrh a ten bude aktívny. „%@“ zostane: znova ho nastavíš ako aktívny v ponuke rozvrhu, v časti „Rozvrhy…“. |
| `calendar.new.first` | These lessons become your timetable. | Z týchto hodín vznikne tvoj rozvrh. |
| `timetables.open` | Timetables… | Rozvrhy… |
| `timetables.title` | Timetables | Rozvrhy |
| `timetables.activate` | Make active | Nastaviť ako aktívny |
| `timetables.active` | Active | Aktívny |
| `timetables.fromSchool` | From your school | Zo školy |
| `edit.done.timetable.activate` | Active timetable changed | Aktívny rozvrh je zmenený |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. | Sú tu skúšky, ale žiadne hodiny, preto sa skúšky pridajú do rozvrhu „%@“. Nič iné sa v ňom nezmení. |
| `calendar.add` | Add as a new timetable | Pridať ako nový rozvrh |
| `calendar.addExams` | Add the exams | Pridať skúšky |
| `calendar.leftOut` | %lld left out / %lld left out | %lld vynechaná / %lld vynechané / %lld vynechanej / %lld vynechaných |
| `calendar.once` | One-time events | Jednorazové udalosti |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. | Neopakujú sa každý týždeň alebo ich názov znie ako skúška. Čo nechceš, to odškrtni. |
| `calendar.as` | Import as | Importovať ako |
| `calendar.as.exam` | Exam | Skúška |
| `calendar.as.lesson` | Single lesson | Jednorazová hodina |
| `calendar.allDay` | all day | celý deň |
| `calendar.showAll` | Show all %lld | Zobraziť všetky (%lld) |
| `calendar.know` | Good to know | Dobré vedieť |
| `calendar.lessons` | Lessons | Hodiny |
| `calendar.nothing` | Nothing is ticked. | Nič nie je zaškrtnuté. |
| `calendar.allThere` | All these exams are already in the timetable. | Všetky tieto skúšky už v rozvrhu sú. |
| `calendar.failed` | It was not imported. Nothing has changed. | Import sa nepodaril. Nič sa nezmenilo. |
| `calendar.done` | Imported: %@ | Importované: %@ |
| `edit.done.calendar.import` | Calendar imported | Kalendár bol importovaný |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. | Tento kalendár je na jeden rozvrh priveľký. Exportuj kratšie obdobie alebo menej predmetov a skús to znova. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. | Toto nie je súbor kalendára. Pohľadaj v školskom systéme export iCal alebo ICS; uložená webová stránka nefunguje. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. | Súbor kalendára je neúplný alebo poškodený. Stiahni ho znova. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. | V tomto kalendári sa nenašli žiadne hodiny ani skúšky. Celodenné udalosti a minulé roky sa vynechávajú. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. | Súbor sa nepodarilo otvoriť. Skontroluj, či tam ešte je a či ho nedrží iný program. |
| `calendar.refused.busy` | Another file window is open. Close it first. | Je otvorené iné okno na výber súboru. Najprv ho zatvor. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. | Teraz sa súbor nedá vybrať. Skús to o chvíľu znova. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. | Kalendár používa neznáme časové pásmo, preto časy neboli prepočítané. Skontroluj ich. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. | Časy boli prepočítané z časového pásma %@ na tvoje. Skontroluj ich. |
| `editor.kind.pageLink` | Link to a page | Odkaz na stránku |
| `editor.hint.pageLink` | Or type [[ and its name | Alebo napíš [[ a jej názov |
| `editor.pagelink.field` | Find a page | Nájsť stránku |
| `editor.pagelink.new` | New page: %@ | Nová stránka: %@ |
| `editor.pagelink.none` | No page called “%@” | Žiadna stránka „%@“ |
| `editor.pagelink.replaces` | The selected words give way to the page’s title | Vybrané slová nahradí názov stránky |
| `editor.pagelink.deleted` | Deleted page | Odstránená stránka |
| `editor.pagelink.missing` | Page not found | Stránka sa nenašla |
| `formats.lost.targets` | where links to pages lead | kam vedú odkazy na stránky |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted | Odkaz je preč a nová stránka je v Nedávno odstránených |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since | Odkaz je preč. Nová stránka ostáva: medzitým sa zmenila |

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
| `settings.animations` | Animations | Animace |
| `settings.animations.default` | Default | Výchozí |
| `settings.animations.faster` | Faster | Rychlejší |
| `settings.animations.none` | None | Žádné |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. | Jak rychle se střídají stránky. Volba Žádné vypne všechny animace. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. | Váš systém žádá méně pohybu, proto jsou animace vypnuté. |
| `nav.more` | one: %lld more / other: %lld more | one: Ještě %lld / few: Ještě %lld / many: Ještě %lld / other: Ještě %lld |
| `countdown.break` | Break | Přestávka |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ | one: %2$@, zbývá %1$lld minuta, konec %3$@ / few: %2$@, zbývají %1$lld minuty, konec %3$@ / many: %2$@, zbývá %1$lld minuty, konec %3$@ / other: %2$@, zbývá %1$lld minut, konec %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ | one: Přestávka, %1$lld minuta, potom %2$@ / few: Přestávka, %1$lld minuty, potom %2$@ / many: Přestávka, %1$lld minuty, potom %2$@ / other: Přestávka, %1$lld minut, potom %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. | Později tu budou archivované rozvrhy i s jejich stránkami. |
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
| `settings.updates` | Updates | Aktualizace |
| `updates.foot.available` | Update available | Nová verze |
| `updates.foot.downloading` | Downloading | Stahuje se |
| `updates.foot.ready` | Update ready | Nová verze čeká |
| `updates.foot.scheduled` | Installs later | Instalace později |
| `updates.foot.preparing` | Preparing the update | Připravuje se |
| `updates.foot.offline` | Waiting for internet | Čeká na internet |
| `updates.foot.failed` | Update failed | Neaktualizováno |
| `updates.foot.verification` | Not installed | Nenainstalováno |
| `updates.foot.diskSpace` | Low disk space | Málo místa |
| `updates.foot.manual` | Update by hand | Ruční instalace |
| `updates.foot.needed` | Update needed | Aktualizujte |
| `updates.head.available` | Tabula %@ is available | Tabula %@ je dostupná |
| `updates.head.downloading` | Downloading Tabula %@ | Stahuje se Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready | Tabula %@ je připravena |
| `updates.head.offline` | No connection | Bez připojení |
| `updates.head.download` | The download stopped | Stahování se zastavilo |
| `updates.head.check` | Tabula could not check for updates | Aktualizace se nepodařilo vyhledat |
| `updates.head.clock` | Check the date of this computer | Zkontrolujte datum v tomto počítači |
| `updates.head.verification` | The update could not be verified | Aktualizaci se nepodařilo ověřit |
| `updates.head.diskSpace` | Not enough disk space | Na disku není dost místa |
| `updates.head.installer` | The update didn’t work | Aktualizace se nezdařila |
| `updates.head.blocked` | Your security software stopped the update | Aktualizaci zastavil bezpečnostní program |
| `updates.head.needed` | Tabula %@ closes a security problem | Tabula %@ opravuje bezpečnostní problém |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. | Nainstaluje se, až Tabulu ukončíte, nebo později, když je její okno zavřené. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. | Aktualizace čeká. Tabula to zkusí znovu sama, až budete online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. | Aktualizace čeká. Zkontrolujte ji znovu, kdy chcete. |
| `updates.text.kept` | You still have version %@ and can keep working. | Stále máte verzi %@ a můžete pracovat dál. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. | Tabula nemohla potvrdit, že soubor je pravý, proto ho nenainstalovala. Nic se nezměnilo. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. | Aktualizace potřebuje %1$@. Na tomto disku je volných %2$@. |
| `updates.text.lost` | Nothing was lost. | Nic se neztratilo. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. | Tabula ještě něco dokončuje. Zkuste to za chvíli znovu. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. | %@. Vaše poznámky zůstanou otevřené a nejdřív se uloží. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. | Tabula nemůže zapisovat do složky, ve které je nainstalovaná. |
| `updates.text.administrator` | Start Tabula normally to update. | Chcete-li aktualizovat, spusťte Tabulu běžným způsobem. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. | Aktualizace selhala dvakrát, proto to Tabula už nezkouší. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. | Tato verze už neumí potvrdit, že je aktualizace pravá. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. | Každá aktualizace má podpis, který umíme vytvořit jen my. Podpis tohoto souboru neseděl: cestou se poškodil, nebo ho někdo změnil. Soubor byl odstraněn. |
| `updates.size.of` | %1$@ of %2$@ | %1$@ z %2$@ |
| `updates.saved` | Your notes are saved first. | Vaše poznámky se nejdřív uloží. |
| `updates.working` | You can keep working | Můžete pracovat dál |
| `updates.link.all` | All changes | Všechny změny |
| `updates.link.means` | What this means | Co to znamená |
| `updates.link.fixed` | What was fixed | Co se opravilo |
| `updates.do.close` | Close | Zavřít |
| `updates.do.later` | Later | Později |
| `updates.do.download` | Download | Stáhnout |
| `updates.do.restart` | Restart to update | Restartovat a aktualizovat |
| `updates.do.restartNow` | Restart now | Restartovat teď |
| `updates.do.tryNow` | Try now | Zkusit teď |
| `updates.do.retry` | Retry | Zkusit znovu |
| `updates.do.tryAgain` | Try again | Zkusit znovu |
| `updates.do.downloadAgain` | Download again | Stáhnout znovu |
| `updates.do.page` | Download page | Stránka ke stažení |
| `updates.do.now` | Update now | Aktualizovat teď |
| `updates.do.check` | Check for updates | Vyhledat aktualizace |
| `updates.banner` | Security update needed. | Je třeba bezpečnostní aktualizace. |
| `updates.banner.name` | Security update | Bezpečnostní aktualizace |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. | Verze %@ opravuje bezpečnostní problém. Číst a psát můžete jako obvykle, ale online funkce jsou vypnuté, dokud neaktualizujete. |
| `updates.banner.offline` | The update needs the internet once. | Aktualizace potřebuje jednou internet. |
| `updates.done` | Updated to %@ | Aktualizováno na %@ |
| `updates.done.closed` | Updated to %@ while the window was closed | Aktualizováno na %@, když bylo okno zavřené |
| `updates.news` | What’s new | Co je nového |
| `updates.news.text` | Changes in %@ and earlier versions | Změny ve verzi %@ a starších |
| `updates.news.none` | No changes are listed yet. | Zatím tu nejsou žádné změny. |
| `updates.line.checking` | Checking for updates | Vyhledávají se aktualizace |
| `updates.line.current` | You are up to date, checked a minute ago | Máte nejnovější verzi, kontrola před minutou |
| `updates.line.current.at` | You are up to date, checked %@ | Máte nejnovější verzi, kontrola %@ |
| `updates.line.last` | Last checked %@ | Poslední kontrola %@ |
| `updates.line.never` | Not checked yet | Zatím bez kontroly |
| `updates.line.noNews` | No news since %@ | Žádné zprávy od %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ | Verze %1$@ je dostupná, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ | Stahuje se, %1$@ z %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. | Tato kopie Tabuly se neaktualizuje sama. |
| `updates.moment` | %1$@ at %2$@ | %1$@ v %2$@ |
| `updates.daily` | Look for updates once a day | Jednou denně hledat aktualizace |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. | GitHub vidí vaši internetovou adresu. Žádné jméno, žádný účet, nic o vašich poznámkách. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. | Bez toho vás Tabula nemůže upozornit na bezpečnostní problémy. Stále můžete kontrolovat ručně. |
| `updates.automatic` | Install updates automatically | Instalovat aktualizace automaticky |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. | Stahuje se na pozadí. Nainstaluje se při ukončení, nebo později, když je okno zavřené. Tabula se nikdy nerestartuje, když ji používáte. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. | Tabula vám o aktualizaci řekne a počká, až ji stáhnete. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. | Chcete-li to použít, zapněte „Jednou denně hledat aktualizace“. |
| `updates.channel` | Channel | Kanál |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. | Beta dostává novinky první a může mít chyby. Pokud se vrátíte na Stabilní, tato verze vám zůstane, dokud ji Stabilní nedožene. |
| `updates.channel.stable` | Stable | Stabilní |
| `updates.channel.beta` | Beta | Beta verze |
| `updates.unsaved` | Save what you were writing? | Uložit, co jste psali? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. | Tabula se musí na chvíli zavřít, aby se aktualizovala. |
| `updates.unsaved.discard` | Don’t save | Neukládat |
| `updates.unsaved.keep` | Keep editing | Upravovat dál |
| `updates.head.preparing` | Preparing the update | Připravuje se aktualizace |
| `updates.head.manual` | Update by hand | Aktualizujte ručně |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. | Toto připojení může být zpoplatněné, proto Tabula čeká na vás. |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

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
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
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
| `settings.animations` | Animations |
| `settings.animations.default` | Default |
| `settings.animations.faster` | Faster |
| `settings.animations.none` | None |
| `settings.animations.text` | How quickly one page follows another. None turns all animations off. |
| `settings.animations.system` | Your system asks for less motion, so animations are off. |
| `nav.more` | one: %lld more / other: %lld more |
| `countdown.break` | Break |
| `countdown.lesson` | one: %2$@, %1$lld minute left, ends %3$@ / other: %2$@, %1$lld minutes left, ends %3$@ |
| `countdown.untilNext` | one: Break, %1$lld minute until %2$@ / other: Break, %1$lld minutes until %2$@ |
| `soon.years` | Timetables you archive, with their pages, will be here later. |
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
| `settings.updates` | Updates |
| `updates.foot.available` | Update available |
| `updates.foot.downloading` | Downloading |
| `updates.foot.ready` | Update ready |
| `updates.foot.scheduled` | Installs later |
| `updates.foot.preparing` | Preparing the update |
| `updates.foot.offline` | Waiting for internet |
| `updates.foot.failed` | Update failed |
| `updates.foot.verification` | Not installed |
| `updates.foot.diskSpace` | Low disk space |
| `updates.foot.manual` | Update by hand |
| `updates.foot.needed` | Update needed |
| `updates.head.available` | Tabula %@ is available |
| `updates.head.downloading` | Downloading Tabula %@ |
| `updates.head.ready` | Tabula %@ is ready |
| `updates.head.offline` | No connection |
| `updates.head.download` | The download stopped |
| `updates.head.check` | Tabula could not check for updates |
| `updates.head.clock` | Check the date of this computer |
| `updates.head.verification` | The update could not be verified |
| `updates.head.diskSpace` | Not enough disk space |
| `updates.head.installer` | The update didn’t work |
| `updates.head.blocked` | Your security software stopped the update |
| `updates.head.needed` | Tabula %@ closes a security problem |
| `updates.text.scheduled` | Installs when you quit Tabula, or later while its window is closed. |
| `updates.text.offline.daily` | The update waits. Tabula tries again by itself when you are online. |
| `updates.text.offline.hand` | The update waits. Check again when you want. |
| `updates.text.kept` | You still have version %@ and can keep working. |
| `updates.text.verification` | Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed. |
| `updates.text.diskSpace` | The update needs %1$@. %2$@ are free on this disk. |
| `updates.text.lost` | Nothing was lost. |
| `updates.text.busy` | Tabula is still finishing something. Try again in a moment. |
| `updates.text.needed` | %@. Your notes stay open and are saved first. |
| `updates.text.notWritable` | Tabula cannot write to the folder it is installed in. |
| `updates.text.repeatedFailure` | The update failed twice, so Tabula stopped trying. |
| `updates.text.keys` | This version can no longer confirm that an update is genuine. |
| `updates.text.means` | Every update carries a signature that only we can make. The one on this file did not match: it was damaged on the way, or changed. The file was deleted. |
| `updates.size.of` | %1$@ of %2$@ |
| `updates.saved` | Your notes are saved first. |
| `updates.working` | You can keep working |
| `updates.link.all` | All changes |
| `updates.link.means` | What this means |
| `updates.link.fixed` | What was fixed |
| `updates.do.close` | Close |
| `updates.do.later` | Later |
| `updates.do.download` | Download |
| `updates.do.restart` | Restart to update |
| `updates.do.restartNow` | Restart now |
| `updates.do.tryNow` | Try now |
| `updates.do.retry` | Retry |
| `updates.do.tryAgain` | Try again |
| `updates.do.downloadAgain` | Download again |
| `updates.do.page` | Download page |
| `updates.do.now` | Update now |
| `updates.do.check` | Check for updates |
| `updates.banner` | Security update needed. |
| `updates.banner.name` | Security update |
| `updates.banner.text` | Version %@ closes a security problem. You can read and write as usual, but online features are off until you update. |
| `updates.banner.offline` | The update needs the internet once. |
| `updates.done` | Updated to %@ |
| `updates.done.closed` | Updated to %@ while the window was closed |
| `updates.news` | What’s new |
| `updates.news.text` | Changes in %@ and earlier versions |
| `updates.news.none` | No changes are listed yet. |
| `updates.line.checking` | Checking for updates |
| `updates.line.current` | You are up to date, checked a minute ago |
| `updates.line.current.at` | You are up to date, checked %@ |
| `updates.line.last` | Last checked %@ |
| `updates.line.never` | Not checked yet |
| `updates.line.noNews` | No news since %@ |
| `updates.line.available` | Version %1$@ is available, %2$@ |
| `updates.line.downloading` | Downloading, %1$@ of %2$@ |
| `updates.line.disabled` | This copy of Tabula does not update itself. |
| `updates.moment` | %1$@ at %2$@ |
| `updates.daily` | Look for updates once a day |
| `updates.daily.on` | GitHub sees your internet address. No name, no account, nothing about your notes. |
| `updates.daily.off` | Without this Tabula cannot tell you about security problems. You can still check by hand. |
| `updates.automatic` | Install updates automatically |
| `updates.automatic.on` | Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it. |
| `updates.automatic.off` | Tabula tells you about an update and waits for you to download it. |
| `updates.automatic.blocked` | Turn on “Look for updates once a day” to use this. |
| `updates.channel` | Channel |
| `updates.channel.text` | Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up. |
| `updates.channel.stable` | Stable |
| `updates.channel.beta` | Beta |
| `updates.unsaved` | Save what you were writing? |
| `updates.unsaved.text` | Tabula has to close for a moment to update. |
| `updates.unsaved.discard` | Don’t save |
| `updates.unsaved.keep` | Keep editing |
| `updates.head.manual` | Update by hand |
| `updates.text.metered` | This connection may cost money, so Tabula waits for you. |
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |

## sk (untranslated)

| Key | English |
|---|---|
| `editor.kind.text` | Text |
| `editor.group.text` | Text |
| `editor.embed.video` | Video |
| `editor.tab.info` | Info |
| `media.group.video` | Video: %@ |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |

## cs (untranslated)

| Key | English |
|---|---|
| `editor.toolbar` | Formatting |
| `editor.text` | Text of the page |
| `editor.title` | Title |
| `editor.untitled` | Untitled |
| `editor.location` | Location |
| `editor.hint` | Type / for homework, tables and more |
| `editor.soon` | Not in this version yet |
| `editor.save.saved` | Saved |
| `editor.save.saving` | Saving… |
| `editor.save.failed` | Not saved. Tabula keeps trying. |
| `editor.save.over` | Not saved |
| `editor.star` | Add star |
| `editor.unstar` | Remove star |
| `editor.homework` | Make homework |
| `editor.homework.line` | %1$@, due %2$@ |
| `editor.homework.open` | Open task |
| `editor.homework.gone` | Deleted task |
| `editor.homework.kept` | Block deleted. The task stays in Tasks. |
| `editor.link` | Link |
| `editor.link.address` | Web or email address |
| `editor.link.remove` | Remove link |
| `editor.link.wrong` | Only secure web addresses (https) and email addresses can be linked. |
| `editor.link.long` | This address is too long to be stored. |
| `editor.link.open` | Open |
| `editor.paste.large` | This is too much to paste at once: at most 20,000 lines or 6 MB. It is still on the clipboard, so you can paste it in smaller parts. |
| `editor.paste.table` | This table is too large to paste at once: at most 5,000 cells. It is still on the clipboard, so you can copy a part of it. |
| `editor.paste.block` | One part of this is too large to paste, or cannot stand here. It is still on the clipboard. |
| `editor.block.embedBlock` | Website |
| `editor.embed.video` | Video |
| `editor.embed.open` | Opens in your browser |
| `editor.embed.broken` | This link can't be shown |
| `editor.embed.copy` | Copy |
| `editor.embed.unopened` | The link could not be opened in your browser. |
| `editor.paste.running` | Pasting a long text. You can go on writing in a moment. |
| `editor.locked.refused` | Your last change could not be stored, and trying again does not help. Copy what you still need before you go on. |
| `editor.locked.discard` | Open the stored version |
| `editor.quit` | Not everything is saved |
| `editor.quit.text` | The last changes of these notes could not be stored. If you quit now, they are lost. |
| `editor.quit.stay` | Keep Tabula open |
| `editor.quit.anyway` | Quit anyway |
| `editor.formula.source` | Formula in LaTeX |
| `editor.formula.inline` | In the line of text |
| `editor.formula.empty` | Write a formula first. |
| `editor.formula.structures` | Formula pieces |
| `editor.formula.symbols` | Symbols |
| `editor.formula.fraction` | Fraction |
| `editor.formula.power` | Power |
| `editor.formula.index` | Index |
| `editor.formula.sqrt` | Square root |
| `editor.formula.root` | n-th root |
| `editor.formula.brackets` | Brackets |
| `editor.formula.sum` | Sum |
| `editor.formula.integral` | Integral |
| `editor.formula.limit` | Limit |
| `editor.formula.vector` | Vector |
| `editor.formula.matrix` | Matrix 2 × 2 |
| `editor.formula.chemistry` | Chemistry |
| `editor.formula.preview` | Preview |
| `editor.formula.unshown` | This formula cannot be shown yet. Check that every brace is closed. |
| `editor.formula.hint` | Tab jumps to the next pair of braces, Shift+Tab to the one before. |
| `editor.formula.view` | How to write the formula |
| `editor.formula.visual` | Visual |
| `editor.formula.field` | Formula, as it will look |
| `editor.formula.keys` | `/` makes a fraction, `^` a power, `_` an index. `Tab` goes to the next box, arrows move through the formula. |
| `editor.formula.latexOnly` | This formula can only be edited as LaTeX. Nothing in it was changed. |
| `editor.formula.unfit` | The note cannot show this formula yet. |
| `editor.formula.long` | The formula is too long. Split it into two. |
| `editor.formula.blocked` | Not pasted: it holds commands that are not allowed in a formula. |
| `editor.formula.deep` | Not pasted: the formula is nested too deeply. |
| `editor.formula.group.basic` | Basic |
| `editor.formula.group.greek` | Greek |
| `editor.formula.group.sets` | Sets |
| `editor.formula.group.arrows` | Arrows |
| `editor.formula.group.geometry` | Geometry |
| `editor.formula.symbol.plusMinus` | Plus or minus |
| `editor.formula.symbol.times` | Times |
| `editor.formula.symbol.divide` | Divided by |
| `editor.formula.symbol.dot` | Dot |
| `editor.formula.symbol.notEqual` | Not equal |
| `editor.formula.symbol.atMost` | Less than or equal |
| `editor.formula.symbol.atLeast` | Greater than or equal |
| `editor.formula.symbol.approximately` | Approximately equal |
| `editor.formula.symbol.infinity` | Infinity |
| `editor.formula.symbol.degree` | Degree |
| `editor.formula.symbol.percent` | Percent |
| `editor.formula.symbol.in` | Element of |
| `editor.formula.symbol.notIn` | Not an element of |
| `editor.formula.symbol.subset` | Subset |
| `editor.formula.symbol.subsetEqual` | Subset or equal |
| `editor.formula.symbol.union` | Union |
| `editor.formula.symbol.intersection` | Intersection |
| `editor.formula.symbol.setMinus` | Set difference |
| `editor.formula.symbol.emptySet` | Empty set |
| `editor.formula.symbol.naturals` | Natural numbers |
| `editor.formula.symbol.integers` | Integers |
| `editor.formula.symbol.rationals` | Rational numbers |
| `editor.formula.symbol.reals` | Real numbers |
| `editor.formula.symbol.forAll` | For all |
| `editor.formula.symbol.exists` | There exists |
| `editor.formula.symbol.to` | Arrow to the right |
| `editor.formula.symbol.from` | Arrow to the left |
| `editor.formula.symbol.both` | Arrow both ways |
| `editor.formula.symbol.implies` | Implies |
| `editor.formula.symbol.iff` | If and only if |
| `editor.formula.symbol.mapsTo` | Maps to |
| `editor.formula.symbol.equilibrium` | Equilibrium |
| `editor.formula.symbol.angle` | Angle |
| `editor.formula.symbol.triangle` | Triangle |
| `editor.formula.symbol.perpendicular` | Perpendicular |
| `editor.formula.symbol.parallel` | Parallel |
| `editor.formula.symbol.congruent` | Congruent |
| `editor.formula.symbol.similar` | Similar |
| `editor.style` | Text style |
| `editor.style.mixed` | Mixed |
| `editor.lists` | List |
| `editor.indent` | Indent |
| `editor.outdent` | Outdent |
| `editor.align.left` | Align left |
| `editor.align.center` | Centre |
| `editor.align.right` | Align right |
| `editor.mark.bold` | Bold |
| `editor.mark.italic` | Italic |
| `editor.mark.underline` | Underline |
| `editor.mark.strike` | Strikethrough |
| `editor.mark.code` | Inline code |
| `editor.mark.superscript` | Superscript |
| `editor.mark.subscript` | Subscript |
| `editor.mark.clear` | Clear formatting |
| `editor.colour.text` | Text colour |
| `editor.colour.highlight` | Highlight |
| `editor.colour.none` | None |
| `editor.colour.red` | Red |
| `editor.colour.orange` | Orange |
| `editor.colour.yellow` | Yellow |
| `editor.colour.green` | Green |
| `editor.colour.blue` | Blue |
| `editor.colour.purple` | Purple |
| `editor.colour.gray` | Grey |
| `editor.kind.homework` | Homework |
| `editor.kind.exam` | Exam |
| `editor.kind.flashcards` | Flashcards |
| `editor.kind.text` | Text |
| `editor.kind.heading1` | Heading 1 |
| `editor.kind.heading2` | Heading 2 |
| `editor.kind.heading3` | Heading 3 |
| `editor.kind.bullets` | Bulleted list |
| `editor.kind.numbers` | Numbered list |
| `editor.kind.checklist` | Checklist |
| `editor.kind.quote` | Quote |
| `editor.kind.callout` | Callout |
| `editor.kind.toggle` | Toggle |
| `editor.kind.code` | Code |
| `editor.kind.table` | Table |
| `editor.kind.formula` | Formula |
| `editor.kind.image` | Picture |
| `editor.kind.file` | File |
| `editor.kind.divider` | Divider |
| `editor.hint.homework` | A task due next lesson |
| `editor.hint.exam` | Link this page to an exam |
| `editor.hint.flashcards` | Questions to revise from |
| `editor.hint.text` | A plain paragraph |
| `editor.hint.heading1` | Large section title |
| `editor.hint.heading2` | Smaller section title |
| `editor.hint.heading3` | Smallest section title |
| `editor.hint.bullets` | Simple points |
| `editor.hint.numbers` | Steps in order |
| `editor.hint.checklist` | Points to tick off |
| `editor.hint.quote` | Somebody else's words |
| `editor.hint.callout` | A note that stands out |
| `editor.hint.toggle` | Text that folds away |
| `editor.hint.code` | Lines of a program |
| `editor.hint.table` | Rows and columns |
| `editor.hint.formula` | Maths or chemistry in LaTeX |
| `editor.hint.image` | A picture from this computer |
| `editor.hint.file` | Any file from this computer |
| `editor.hint.divider` | A line between parts |
| `editor.group.school` | School |
| `editor.group.blocks` | Blocks |
| `editor.group.text` | Text |
| `editor.group.media` | Media and data |
| `editor.preview.homework` | Also shows in Tasks and on the lesson. |
| `editor.slash` | Insert a block |
| `editor.slash.none` | No block called “%@” |
| `editor.slash.move` | ↑↓ Move |
| `editor.slash.insert` | Enter Insert |
| `editor.slash.close` | Esc Close |
| `editor.handle.add` | Add a block below |
| `editor.handle.menu` | Move the block or open its menu |
| `editor.menu` | Block |
| `editor.menu.turnInto` | Turn into |
| `editor.menu.colour` | Colour |
| `editor.menu.callout` | Kind of callout |
| `editor.menu.language` | Language |
| `editor.menu.flashcard` | Make flashcard |
| `editor.menu.above` | Insert block above |
| `editor.menu.below` | Insert block below |
| `editor.menu.up` | Move up |
| `editor.menu.down` | Move down |
| `editor.menu.link` | Copy link to block |
| `editor.menu.duplicate` | Duplicate |
| `editor.menu.page` | Move to another page |
| `editor.menu.delete` | Delete |
| `editor.language.none` | Plain text |
| `editor.callout.note` | Note |
| `editor.callout.definition` | Definition |
| `editor.callout.formula` | Formula |
| `editor.callout.exam-tip` | Exam tip |
| `editor.callout.warning` | Warning |
| `editor.toggle.open` | Unfold |
| `editor.toggle.close` | Fold |
| `editor.tab.insert` | Insert |
| `editor.tab.format` | Format |
| `editor.tab.style` | Style |
| `editor.tab.info` | Info |
| `editor.insert.hint` | Click an item, or press Enter on it |
| `editor.paper` | Paper |
| `editor.paper.plain` | Plain |
| `editor.paper.cream` | Cream |
| `editor.paper.tint` | Subject tint |
| `editor.paper.dark` | Dark |
| `editor.width` | Page width |
| `editor.width.reading` | Reading width |
| `editor.width.full` | Full width |
| `editor.info.lesson` | Lesson |
| `editor.info.homework` | Homework from this page |
| `editor.info.outline` | On this page |
| `editor.info.outline.none` | No headings yet. |
| `editor.info.linked` | Linked from |
| `editor.info.linked.none` | No page links here yet. |
| `editor.focus` | Focus mode |
| `editor.table.menu` | Table menu |
| `editor.table.row` | Row %lld |
| `editor.table.column` | Column %lld |
| `editor.table.rowMenu` | Row |
| `editor.table.columnMenu` | Column |
| `editor.table.headerRow` | Header row |
| `editor.table.headerColumn` | Header column |
| `editor.table.rowColour` | Row colour |
| `editor.table.columnColour` | Column colour |
| `editor.table.cellColour` | Cell colour |
| `editor.table.tableColour` | Table colour |
| `editor.table.headerColour` | Header row colour |
| `editor.table.rowAbove` | Insert row above |
| `editor.table.rowBelow` | Insert row below |
| `editor.table.columnLeft` | Insert column left |
| `editor.table.columnRight` | Insert column right |
| `editor.table.duplicateRow` | Duplicate row |
| `editor.table.duplicateColumn` | Duplicate column |
| `editor.table.width` | Column width |
| `editor.table.widthOf` | Width of column %lld |
| `editor.table.equal` | Equal widths |
| `editor.table.merge` | Merge cells |
| `editor.table.split` | Split cell |
| `editor.table.clear` | Clear cells |
| `editor.table.selectRow` | Select row |
| `editor.table.selectColumn` | Select column |
| `editor.table.selectTable` | Select table |
| `editor.table.deleteRow` | Delete row |
| `editor.table.deleteColumn` | Delete column |
| `editor.table.block` | Table as a block |
| `editor.table.delete` | Delete table |
| `editor.table.why.merge` | Select at least two cells. |
| `editor.table.why.split` | Only a merged cell can be split. |
| `editor.table.why.crossed` | A merged cell reaches out of it. |
| `editor.why.code` | Not in a code block. |
| `editor.why.toggle` | Not in the title of a toggle. |
| `editor.why.table` | Not inside a table. |
| `editor.why.cells` | Not on several cells at once. |
| `editor.why.block` | Not on this block. |
| `editor.why.list` | Only in a list, when there is a level to go to. |
| `editor.why.files` | Pictures and files cannot be kept in a note yet. |
| `editor.why.undo` | Nothing to undo in this note. |
| `editor.why.redo` | Nothing to redo in this note. |
| `editor.locked.newer` | This page was edited in a newer version. Update Tabula to edit it here. |
| `editor.locked.damaged` | Part of this page could not be read. What can be read is shown; nothing can be changed. |
| `editor.locked.unchecked` | This page came from outside and has not been checked yet. It can be read. |
| `editor.locked.incomplete` | A part of this page has not arrived yet. It can be edited as soon as it is here. |
| `editor.locked.deleted` | This page is in Recently deleted. Restore it to edit it. |
| `editor.locked.gone` | This page can no longer be changed. Copy what you wrote last before you leave it. |
| `editor.locked.leaving` | Tabula is about to restart for an update. |
| `editor.locked.unfit` | This page has content that does not fit together, so it cannot be changed now. Nothing is lost. |
| `editor.recovered` | Recovered text |
| `editor.recovered.text` | This was written on one device while the block was moved or joined on another. |
| `editor.recovered.incomplete` | May be incomplete |
| `editor.recovered.insert` | Insert |
| `editor.recovered.dismiss` | Dismiss |
| `editor.ink.copy` | Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged. |
| `editor.ink.cut` | Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history. |
| `editor.file.missing` | This file is not here yet. |
| `editor.file.elsewhere` | The file is not on this computer. |
| `editor.file.failed` | The file could not be read. |
| `editor.file.again` | Try again |
| `editor.block.newer` | Made with a newer version |
| `editor.block.unknown` | This block needs a newer version of Tabula |
| `editor.block.taskItem` | To-do |
| `editor.block.homeworkBlock` | Homework |
| `editor.block.image` | Picture |
| `editor.block.fileAttachment` | File |
| `editor.block.pageBreak` | Page break |
| `editor.block.cueBlock` | Question and notes |
| `editor.block.examLink` | Exam |
| `editor.block.flashcardBlock` | Flashcard |
| `editor.block.quizBlock` | Quiz |
| `editor.block.mindMapBlock` | Mind map |
| `editor.block.aiPageBlock` | Learning page |
| `editor.block.audioBlock` | Audio |
| `editor.block.recordingBlock` | Lesson recording |
| `editor.block.documentBlock` | Document |
| `editor.block.inkBlock` | Drawing |
| `editor.block.lessonChip` | Lesson |
| `editor.block.pageChip` | Page link |
| `pages.actions` | Actions for %@ |
| `pages.rename` | Rename |
| `pages.subpage` | New subpage |
| `pages.move` | Move to… |
| `pages.move.confirm` | Move |
| `pages.move.subject` | Subject |
| `pages.move.parent` | Under page |
| `pages.move.top` | None (top level) |
| `pages.trash` | Move to Recently deleted |
| `pages.unsaved` | A note is not saved yet. Nothing was changed. |
| `pages.sort` | Sort by |
| `pages.sort.updated` | Updated |
| `pages.sort.created` | Created |
| `pages.sort.title` | Title |
| `pages.sort.reverse` | Reverse the order |
| `pages.restore` | Restore |
| `pages.purge` | Delete permanently |
| `pages.purged` | Deleted permanently |
| `pages.purge.title` | Delete “%@” permanently? |
| `pages.purge.text` | This cannot be undone. |
| `pages.purge.subpages` | one: %lld subpage goes with it. / other: %lld subpages go with it. |
| `pages.purge.backups` | one: %lld backup made before still has it. / other: %lld backups made before still have it. |
| `pages.purge.refused` | This page was kept. It could not be deleted. |
| `pages.purge.refused.notDeleted` | This page is not in Recently deleted any more, so it was kept. |
| `pages.trash.hint` | Each page is deleted for good after 30 days, unless a file in it has unsaved changes. |
| `pages.trash.none` | Nothing was deleted lately. |
| `pages.trash.deleted` | Deleted %@ |
| `pages.trash.subpages` | one: %lld subpage / other: %lld subpages |
| `pages.refused` | The page could not be changed. |
| `pages.refused.deleted` | The page is in Recently deleted. Restore it first. |
| `pages.refused.circle` | A page cannot go below itself. |
| `pages.refused.tooDeep` | Pages can be nested 32 levels deep at most. |
| `pages.refused.textTooLong` | The name is too long. |
| `pages.search.title` | Search |
| `pages.search.hint` | Type a word from a note, a task, an exam or a subject. |
| `pages.search.busy` | Searching… |
| `pages.search.none` | Nothing found for “%@”. |
| `pages.search.partial` | Some changes are still being indexed, so something may be missing. |
| `pages.search.count` | one: %lld result / other: %lld results |
| `pages.search.all` | Show all results for “%@” |
| `edit.done.page.create` | Page created |
| `edit.done.page.rename` | Page renamed |
| `edit.done.page.move` | Page moved |
| `edit.done.page.star` | Page starred |
| `edit.done.page.unstar` | Star removed |
| `edit.done.page.delete` | Moved to Recently deleted |
| `edit.done.page.restore` | Page restored |
| `pages.purge.changed` | You changed “%@” in another program and have not kept the new version. If you delete this page for good, your changes are deleted too. |
| `media.picture` | Picture: %@ |
| `media.picture.none` | Picture without a description |
| `media.group.file` | File: %@ |
| `media.group.sound` | Sound: %@ |
| `media.group.video` | Video: %@ |
| `media.bar` | Picture |
| `media.describe` | Describe |
| `media.describe.title` | Describe this picture |
| `media.describe.hint` | Read aloud by a screen reader. Not shown in the note. |
| `media.caption` | Caption |
| `media.caption.add` | Add a caption |
| `media.align.left` | Align left |
| `media.align.center` | Align centre |
| `media.align.right` | Align right |
| `media.width` | Width |
| `media.size` | Size |
| `media.size.quarter` | Quarter |
| `media.size.half` | Half |
| `media.size.three` | Three quarters |
| `media.size.full` | Full width |
| `media.size.natural` | Natural size |
| `media.replace` | Replace |
| `media.replace.kind` | This is not a picture the page can show. |
| `media.replace.large` | This picture is too large to show in the page (more than 100 megapixels or 200 MB). |
| `media.save` | Save a copy |
| `media.saved` | Copy saved |
| `media.more` | More |
| `media.remove` | Remove |
| `media.larger` | Show larger |
| `media.larger.title` | Larger picture |
| `media.close` | Close |
| `media.other` | Open in another program |
| `media.folder` | Show in folder |
| `media.open` | Open |
| `media.wait` | Waiting for sync |
| `media.wait.picture` | This picture is still on another computer. |
| `media.wait.reason` | This file is still on another computer. |
| `media.wait.size` | Waiting for sync, %@ |
| `media.broken` | This picture can’t be shown |
| `media.broken.line` | The file is still in your note. |
| `media.toolarge.pixels` | Too large to show in the page (%@ megapixels). |
| `media.toolarge.size` | Too large to show in the page (%@). |
| `media.copying` | Copying, %1$@ of %2$@ |
| `media.waiting` | Waiting |
| `media.cancel` | Cancel copying |
| `media.dismiss` | Dismiss |
| `media.copied` | Copied |
| `media.failed` | That did not work. Try again. |
| `media.lands.picture` | Picture lands here |
| `media.lands.file` | File lands here |
| `media.lands.files` | one: %lld file lands here / few: %lld files land here / many: %lld files land here / other: %lld files land here |
| `media.play` | Play |
| `media.pause` | Pause |
| `media.position` | Position |
| `media.mute` | Mute |
| `media.unmute` | Unmute |
| `media.fullscreen` | Full screen |
| `media.speed` | Speed |
| `media.changed` | Changed in another program. |
| `media.keep` | Keep the new version |
| `media.discard` | Discard |
| `media.discard.title` | Discard the changes to “%1$@”? |
| `media.discard.line` | What was changed in another program is deleted. It cannot be undone. |
| `media.lost` | Not put into the note: %1$@ |
| `media.discarded` | Your changes were discarded. Other files you saved in the same folder are still there: %@. |
| `media.kind.picture` | %@ picture |
| `media.kind.sound` | %@ sound |
| `media.kind.video` | %@ video |
| `media.kind.archive` | %@ archive |
| `media.kind.document` | %@ document |
| `media.kind.slides` | %@ presentation |
| `media.kind.sheet` | %@ spreadsheet |
| `media.kind.program` | %@ program |
| `media.kind.text` | %@ text |
| `media.kind.file` | %@ file |
| `media.kind.none` | File |
| `media.refused.size` | %@. A file can have at most 2 GB. Shorten it, or paste a link to it. |
| `media.refused.tooLarge` | A file can have at most 2 GB. |
| `media.refused.empty` | This file is empty, so there is nothing to keep. |
| `media.refused.folder` | This is a folder. Drop the files inside it instead. |
| `media.refused.notAFile` | This is a folder. Drop the files inside it instead. |
| `media.refused.diskFull` | There is not enough space on this computer. Nothing was copied. |
| `media.refused.unreadable` | The file cannot be read. It may be gone, or another program holds it. |
| `media.refused.changedWhileCopied` | Another program changed the file while it was copied. Try again. |
| `media.refused.uploadEnded` | The copying was stopped. Try again. |
| `media.refused.wrongPlace` | The copying was stopped. Try again. |
| `media.refused.malformed` | The copying was stopped. Try again. |
| `media.refused.tooManyUploads` | Too many files at once. Wait, then try again. |
| `media.refused.pageMissing` | This page is gone. |
| `media.refused.pageDeleted` | This page is in Recently deleted. |
| `media.refused.notANote` | Files can be added to notes only. |
| `media.refused.notFound` | This file is no longer here. |
| `media.refused.fileMissing` | This file is not on this computer. |
| `media.refused.fileDamaged` | This file is damaged. |
| `media.refused.notOpenable` | Update Tabula to open this. |
| `media.refused.nothingNew` | There is no new version. |
| `media.refused.inUse` | The file is open in another program. Close it there first. |
| `media.refused.busy` | A dialog is open already. |
| `media.refused.notAvailable` | That is not possible here. |
| `formats.export` | Export as Markdown |
| `formats.import` | Import Markdown file |
| `formats.saved` | Saved as %@. |
| `formats.saved.lost` | Saved. %@ could not keep: %@. |
| `formats.lost.look` | colours and layout |
| `formats.lost.school` | links to homework, exams and lessons |
| `formats.lost.blocks` | special blocks |
| `formats.lost.files` | files that are not on this computer |
| `formats.export.failed` | The note could not be exported. |
| `formats.refused.large` | This file is too large for one note. |
| `formats.refused.table` | A table in this file has too many cells. |
| `formats.refused.nested` | This file nests lists or quotes too deeply. |
| `formats.refused.binary` | This file is not readable text. |
| `formats.refused.failed` | The file could not be imported. Nothing was added. |
| `formats.due` | (due %@) |
| `formats.focus.on` | Focus mode. Press Esc to leave. |
| `formats.lost.tables` | formulas, highlighting and pictures inside complex tables |
| `formats.lost.empty` | empty lines |
| `formats.lost.ai` | which text was made by AI |
| `formats.imported.frontMatter` | Imported. The settings block at the top of the file was left out. |
| `formats.refused.slow` | This file is too complex to read. Nothing was added. |
| `formats.reading` | Reading the file… |
| `formats.exportAs` | Export as… |
| `formats.export.as` | Export as %@ |
| `formats.name.text` | Plain text |
| `formats.name.web` | Web page |
| `formats.lost.formulas` | formulas as equations (they are written as LaTeX) |
| `formats.lost.attached` | the content of files (only their names) |
| `formats.exporting` | Exporting… |
| `formats.export.inUse` | The file could not be replaced. Close it in the other program and try again. |
| `formats.export.tooLarge` | The note is too large to export with its pictures (over 200 MB). |
| `formats.export.disk` | The disk did not accept the file. Check the free space and the folder, then try again. |
| `formats.lost.links` | addresses that do not start with https (their words stay) |
| `pages.group.notes` | Notes |
| `pages.group.commands` | Commands |
| `pages.column.name` | Name |
| `pages.trash.left` | one: %lld day left / other: %lld days left |
| `pages.trash.kept` | Not deleted yet: you have unsaved changes in “%@”. |
| `pages.purge.held` | “%@” is open in another program. Close it, then delete the page. |
| `pages.purge.show` | Show in folder |
| `editor.kind.embed` | Website or video |
| `editor.hint.embed` | A page or an online video in the note |
| `editor.embed.offer` | What to do with this link |
| `editor.embed.as.page` | Embed |
| `editor.embed.as.page.text` | The page itself, in your note |
| `editor.embed.as.card` | Link card |
| `editor.embed.as.card.text` | Its title and address |
| `editor.embed.as.link` | Plain link |
| `editor.embed.as.link.text` | Keep the text as it is |
| `editor.embed.choose` | ↓ Choose |
| `editor.embed.keep` | Esc Keep the link |
| `editor.embed.address` | Address of a website or video |
| `editor.embed.hint` | Nothing is loaded before you choose. |
| `editor.embed.wrong` | This is not the address of a website. |
| `editor.embed.checking` | Checking… |
| `editor.embed.refused` | This site can't be shown inside another app, so it's a link card. |
| `editor.embed.noAnswer` | Tabula couldn't check this page, so it's a link card. |
| `editor.embed.local` | Pages in your own network open only in the browser. |
| `editor.embed.untitled` | The page has no title that Tabula could read. |
| `editor.embed.closed` | This page kept taking the keyboard, so Tabula closed it. |
| `editor.embed.offline` | You're offline |
| `editor.embed.load` | Load |
| `editor.embed.browser` | Open in browser |
| `editor.embed.asCard` | Show as card |
| `editor.embed.asPage` | Show as page |
| `editor.embed.more` | More |
| `editor.embed.address.copy` | Copy address |
| `editor.embed.refresh` | Refresh title |
| `editor.embed.smaller` | Smaller |
| `editor.embed.larger` | Larger |
| `editor.embed.auto` | Automatic height |
| `editor.embed.height` | Height of the page |
| `editor.embed.inside` | You're in the page. |
| `editor.embed.way` | Tab past its end to leave. |
| `editor.embed.way.other` | Or switch to another window and back. |
| `editor.embed.leave` | Leave |
| `editor.embed.wants` | This page wants to open %@ |
| `editor.embed.allow` | Open |
| `editor.embed.deny` | Not now |
| `editor.embed.drop` | Drops land beside this page |
| `editor.embed.drop.text` | The website never gets your file. |
| `settings.embeds` | Load embedded pages only when I click them |
| `settings.embeds.text` | A page in a note contacts its website when the note shows it, as in a browser. The website doesn't see your note. |
| `spell.title` | Spell-check |
| `spell.about` | Dictionaries and your own words |
| `spell.switch` | Mark misspelt words in notes |
| `spell.switch.text` | The check runs on this computer. Your notes don't leave it. |
| `spell.packs` | Dictionaries |
| `spell.unhosted` | This version of Tabula can't download dictionaries yet. |
| `spell.others` | No dictionary yet: %@ |
| `spell.pack.offered` | Not installed, %@ |
| `spell.pack.downloading` | Downloading, %@ of %@ |
| `spell.pack.ready` | Installed, %@. Works offline. |
| `spell.pack.damaged` | This dictionary is damaged and isn't used. |
| `spell.error.offline` | Not downloaded: no internet connection. |
| `spell.error.server` | Not downloaded: the server didn't answer as it should. |
| `spell.error.damaged` | Not downloaded: the file arrived damaged, so it was thrown away. |
| `spell.error.diskSpace` | Not downloaded: there isn't enough space on the disk. |
| `spell.error.blocked` | Not downloaded: its folder can't be written to. |
| `spell.error.internal` | Not downloaded: something went wrong in Tabula. |
| `spell.download` | Download (%@) |
| `spell.update` | Update (%@) |
| `spell.remove` | Remove |
| `spell.remove.left` | The dictionary isn't used any more, but its files could not be deleted. |
| `spell.source` | where it comes from |
| `spell.own` | Your own words |
| `spell.own.none` | Words that you add from a note are listed here. |
| `spell.own.remove` | Remove %@ |
| `spell.wait` | Looking for suggestions… |
| `spell.none` | No suggestions |
| `spell.add` | Add to dictionary |
| `spell.ignore` | Ignore for now |
| `spell.line.noPack` | Misspelt words aren't marked. Missing dictionary: %@. |
| `spell.line.coming` | Misspelt words will be marked soon. Downloading the dictionary: %@. |
| `spell.line.off` | Spell-check is switched off. |
| `spell.line.notAvailable` | Spell-check isn't available yet for: %@. |
| `spell.line.damaged` | Misspelt words aren't marked. Damaged dictionary: %@. |
| `spell.line.paused` | Spell-check rests until you start Tabula again. Language: %@. |
| `spell.line.noWorker` | Spell-check could not start. |
| `spell.settings` | Spell-check settings |
| `spell.dismiss` | Don't show this again |
| `edit.done.word.add` | Word added to your dictionary |
| `edit.done.word.remove` | Word removed from your dictionary |
| `spell.language` | Language |
| `spell.language.second` | Second language |
| `spell.language.none` | No spell-check |
| `spell.language.noSecond` | No second language |
| `spell.language.lacks` | %@ (no dictionary) |
| `edit.done.page.languages` | Language of the note changed |
| `editor.cue.group` | Hide notes to test yourself |
| `editor.cue.all` | Show all |
| `editor.cue.hide` | Hide notes |
| `editor.cue.show` | Show the answer |
| `editor.cue.show.to` | Show the answer to: %@ |
| `editor.cue.close` | Hide the answer |
| `editor.cue.close.to` | Hide the answer to: %@ |
| `editor.cue.question` | Question |
| `editor.cue.answer` | Notes |
| `editor.cue.copy` | Hidden answers were left out. |
| `editor.why.cue` | Not in a question |
| `editor.kind.cue` | Question and notes |
| `editor.hint.cue` | Hide the notes and test yourself |
| `editor.cue.cut` | Show the hidden answers before you cut or drag them. |
| `formats.print` | Print… |
| `formats.print.failed` | The print window could not be opened. |
| `formats.preparing` | Preparing the pages… |
| `formats.pdf.dialog` | Choose “Save as PDF” in the print window. |
| `formats.paper` | Paper and margins |
| `formats.paper.open` | Paper and margins… |
| `formats.paper.size` | Paper size |
| `formats.paper.size.a4` | A4 (210 × 297 mm) |
| `formats.paper.size.letter` | Letter (8.5 × 11 in) |
| `formats.paper.margin` | Margins |
| `formats.paper.margin.normal` | Normal |
| `formats.paper.margin.narrow` | Narrow |
| `formats.paper.margin.wide` | Wide |
| `formats.lost.folding` | folding (everything is shown open) |
| `formats.lost.live` | live websites and videos (their address is printed) |
| `formats.lost.small` | full-size formulas (the longest are very small) |
| `calendar.import` | Import a calendar file… |
| `calendar.title` | Import a calendar file |
| `calendar.defaultName` | Imported timetable |
| `calendar.new` | These lessons become a new timetable, which becomes the active one. “%@” is kept: you can make it active again under “Timetables…” in the menu of the timetable. |
| `calendar.new.first` | These lessons become your timetable. |
| `timetables.open` | Timetables… |
| `timetables.title` | Timetables |
| `timetables.activate` | Make active |
| `timetables.active` | Active |
| `timetables.fromSchool` | From your school |
| `edit.done.timetable.activate` | Active timetable changed |
| `calendar.into` | There are exams but no lessons, so the exams go into “%@”. Nothing else in it changes. |
| `calendar.add` | Add as a new timetable |
| `calendar.addExams` | Add the exams |
| `calendar.leftOut` | %lld left out / %lld left out |
| `calendar.once` | One-time events |
| `calendar.once.hint` | They do not repeat every week, or their name sounds like an exam. Untick what you do not want. |
| `calendar.as` | Import as |
| `calendar.as.exam` | Exam |
| `calendar.as.lesson` | Single lesson |
| `calendar.allDay` | all day |
| `calendar.showAll` | Show all %lld |
| `calendar.know` | Good to know |
| `calendar.lessons` | Lessons |
| `calendar.nothing` | Nothing is ticked. |
| `calendar.allThere` | All these exams are already in the timetable. |
| `calendar.failed` | It was not imported. Nothing has changed. |
| `calendar.done` | Imported: %@ |
| `edit.done.calendar.import` | Calendar imported |
| `calendar.refused.tooLarge` | This calendar is too large for one timetable. Export a shorter period or fewer courses and try again. |
| `calendar.refused.notACalendar` | This is not a calendar file. Look for an iCal or ICS export at your school; a saved web page does not work. |
| `calendar.refused.damaged` | The calendar file is incomplete or damaged. Download it again. |
| `calendar.refused.noLessons` | No lessons or exams were found in this calendar. All-day events and past years are left out. |
| `calendar.refused.unreadable` | The file could not be opened. Check that it is still there and that no other program holds it. |
| `calendar.refused.busy` | Another file window is open. Close it first. |
| `calendar.refused.notAvailable` | A file cannot be chosen now. Try again in a moment. |
| `import.calendar.notice.unknownTimeZone` | The calendar uses an unknown time zone, so its times were not converted. Check them. |
| `import.calendar.notice.convertedTimeZone` | Times were converted from the time zone %@ to yours. Check them. |
| `error.mayBeDone` | The answer was lost. If you were adding or changing something, it may already be done: look before you try again. |
| `editor.kind.pageLink` | Link to a page |
| `editor.hint.pageLink` | Or type [[ and its name |
| `editor.pagelink.field` | Find a page |
| `editor.pagelink.new` | New page: %@ |
| `editor.pagelink.none` | No page called “%@” |
| `editor.pagelink.replaces` | The selected words give way to the page’s title |
| `editor.pagelink.deleted` | Deleted page |
| `editor.pagelink.missing` | Page not found |
| `formats.lost.targets` | where links to pages lead |
| `editor.pagelink.undone` | Link removed, and the new page moved to Recently deleted |
| `editor.pagelink.kept` | Link removed. The new page stays: it was changed since |
