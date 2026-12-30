# Desktop-only interface texts

72 texts have no equivalent in the mobile string catalogue. Source of truth: `desktop.json` (`untranslated` and `review` list the languages).

| Language | State |
|---|---|
| en | source |
| sk, cs | proposed, awaiting the owner's review |
| de | **untranslated**: all 71 show the English text |
| fr | **untranslated**: all 71 show the English text |
| hu | **untranslated**: all 71 show the English text |
| ja | **untranslated**: all 71 show the English text |
| pl | **untranslated**: all 71 show the English text |
| ro | **untranslated**: all 71 show the English text |
| sr | **untranslated**: all 71 show the English text |
| sr-Latn | **untranslated**: all 71 show the English text |
| uk | **untranslated**: all 71 show the English text |
| zh-Hans | **untranslated**: all 71 show the English text |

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
| `soon.editing` | This comes when you can edit your planner here. | Toto príde, keď tu budete môcť upravovať svoj plán. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. | Poznámky sú ďalší krok. Nájdete tu všetky stránky predmetu %@. |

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
| `soon.editing` | This comes when you can edit your planner here. | Toto přijde, až tu budete moci upravovat svůj plán. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. | Poznámky jsou další krok. Najdete tu všechny stránky předmětu %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |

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
| `soon.editing` | This comes when you can edit your planner here. |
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
| `soon.subject` | Notes are the next step. Here you will find all pages of %@. |
