<script lang="ts">
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import type { AbsenceGroupView } from "../bindings/AbsenceGroupView";
  import type { AbsenceSettingsInput } from "../bindings/AbsenceSettingsInput";
  import { absences, absenceSettingsForm, setAbsence, subjectAllowances } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import Chip from "../ui/Chip.svelte";
  import Command from "../ui/Command.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import type { IconName } from "../ui/icons";
  import ListRow from "../ui/ListRow.svelte";
  import PlusTile from "../ui/PlusTile.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import AbsenceDialog from "./AbsenceDialog.svelte";
  import AbsenceLimit from "./AbsenceLimit.svelte";
  import AbsenceSettings from "./AbsenceSettings.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatTime, upperFirst } from "./format";
  import { missedLessons, type Missed } from "./asks";
  import { load } from "./load.svelte";
  import { newPage } from "./pageActions.svelte";
  import { bySeverity, bySubject } from "./logic";
  import { arrows, focusList } from "./nav";
  import { command } from "./menus";
  import { area, named, offer } from "../ui/offers";
  import { planner, trackAbsences } from "./planner.svelte";
  import { dayText, periodText } from "./texts";

  const answer = load(absences, 30_000);
  const summary = $derived(answer.data?.summary);
  const today = $derived(shell.day.data?.date);
  const now = $derived(shell.day.data?.now ?? 0);
  const asked = $derived(page.url.searchParams);
  const view = $derived(asked.get("view") === "lessons" ? "lessons" : "subjects");
  let picked = $state<string>();
  let adding = $state(false);
  let shownDays = $state(10);

  const keyOf = (group: AbsenceGroupView) => `${group.subject?.id}/${group.lessonType ?? ""}`;
  // Which way counts stands in the settings, not in the summary. Overall there is one total and no limit at all.
  const rules = load(absenceSettingsForm, 60_000);
  const isOverall = $derived(rules.data?.mode === "overall");
  const groups = $derived(isOverall ? bySubject(summary?.groups ?? []) : bySeverity(summary?.groups ?? []));
  const selected = $derived(groups.find((group) => keyOf(group) === picked) ?? groups[0]);
  const over = $derived(isOverall ? [] : groups.filter((group) => group.level === "exceeded"));
  const nameOf = (group: AbsenceGroupView) => [group.subject?.name, group.lessonType && kindName("lessonType", group.lessonType)].filter(Boolean).join(", ");

  const total = $derived(summary?.total ?? 0);
  const found = load(missedLessons, 60_000);
  const missed = $derived<Missed[]>(found.data ?? []);
  const byTime = (a: Missed, b: Missed) => (a.lesson?.start ?? 0) - (b.lesson?.start ?? 0);
  const days = $derived([...new Set(missed.map((record) => record.date))].slice(0, shownDays).map((date) => ({ date, records: missed.filter((record) => record.date === date).sort(byTime) })));
  const dayCount = $derived(new Set(missed.map((record) => record.date)).size);
  const opened = $derived(missed.find((record) => record.id === asked.get("record")));
  const sameDay = $derived(opened ? missed.filter((record) => record.date === opened.date && record.id !== opened.id).sort(byTime) : []);
  const ofSelected = $derived(missed.filter((record) => !record.isCancelled && record.subject?.id === selected?.subject?.id && (!selected?.lessonType || record.lessonType === selected.lessonType)));

  let limiting = $state.raw<{ group: AbsenceGroupView; own: boolean }>();
  let settings = $state.raw<AbsenceSettingsInput>();
  const openSettings = () => absenceSettingsForm().then((form) => (settings = form), planner.fail);
  async function openLimit(group: AbsenceGroupView) {
    if (!group.subject) return openSettings(); // all subjects together: the usual limit is the only one
    const answer = await subjectAllowances(group.subject.id).catch(planner.fail);
    if (answer) limiting = { group, own: (group.lessonType ?? "") in answer.allowances };
  }

  /** The state in words with its sign; the levels are the core's. */
  function stateOf({ level, count, difference }: AbsenceGroupView): [IconName, string, string?] {
    if (level === "exceeded") return ["over", t("absences.state.over", difference ?? 0), langOf("absences.state.over")];
    if (level === "reached") return ["warning", t("absences.state.reached"), langOf("absences.state.reached")];
    if (level === "noAllowance") return ["fine", t("absences.state.noLimit"), langOf("absences.state.noLimit")];
    if (!count) return ["fine", t("absences.state.none"), langOf("absences.state.none")];
    return ["fine", t("absences.state.under", difference ?? 0), langOf("absences.state.under")];
  }
  const counted = ({ count, allowance }: AbsenceGroupView) => (allowance === null ? t("absences.line.missed", count) : t("absences.counted", count, allowance));
  /** The limit is the middle of the bar. */
  const fill = ({ count, allowance }: AbsenceGroupView) => (allowance ? Math.min(100, (count / allowance) * 50) : count ? 100 : 0);
  function pick(group: AbsenceGroupView) {
    picked = keyOf(group);
    if (!shell.inspectorOpen) shell.toggleInspector();
  }
  const link = (record: Missed) => `${resolve("/absences")}?view=lessons&record=${record.id}`;
  const nameOfRecord = (record: Missed) => record.subject?.name ?? t("today.noSubject");
  const when = ({ lesson }: Missed) => lesson && (periodText(lesson) || formatTime(region(), lesson.startTime));
  const clear = (record: Missed) => planner.act(() => setAbsence(record.lessonId, record.date, false));
  async function remove(record: Missed) {
    if (!(await clear(record))) return;
    await goto(resolve("/absences?view=lessons"));
    focusList();
  }
  /** What a missed lesson's row and page offer. */
  const ofRecord = (record: Missed) => named(nameOfRecord(record), [
    !record.isCancelled && record.id !== asked.get("record") && command("absences.catchUp", "page", () => goto(resolve(`/absences?view=lessons&record=${record.id}`))),
    record.id === asked.get("record") && command("nav.newPage", "plus", () => newPage({ subjectId: record.subject?.id })),
    record.isCancelled
      ? command("absences.remove", "trash", () => clear(record), { danger: true })
      : command("lesson.present", "trash", () => (record.id === asked.get("record") ? remove(record) : clear(record)), { danger: true }),
  ]);
  const ofGroup = (group: AbsenceGroupView) => named(nameOf(group), [
    !isOverall && command("absences.limit.change", "priority", () => openLimit(group)),
    command("absences.excuse", "check", () => {}, { reason: t("soon.excused") }),
    command("absences.export", "page", () => {}, { reason: t("soon.export") }),
  ]);
  /** Counted overall, a subject's row has no command that works: its tooltip says why. */
  const idle = $derived(isOverall ? `${t("soon.excused")} ${t("soon.export")}` : undefined);
  const short = (date: string) => formatDate(region(), date, { weekday: "short", day: "numeric", month: "long" });
</script>

<svelte:head><title>{t("settings.absences.title")} – Tabula</title></svelte:head>

{#if opened}
  <div class="pad" {@attach area(() => ofRecord(opened!))}>
    <a class="crumb" href={resolve("/absences?view=lessons")} lang={langOf("absences.missed")}><Icon name="back" />{t("absences.missed")}</a>
    <div class="paper">
      <h1 lang={langOf("absences.catchUp.title")}>{t("absences.catchUp.title", nameOfRecord(opened))}</h1>
      <div class="facts">
        {#if opened.subject}<Chip href={resolve("/subject/[id]", { id: opened.subject.id })}><SubjectTile subject={opened.subject} size={18} />{opened.subject.name}</Chip>{/if}
        <Chip fact icon="calendar"><span class="num">{[short(opened.date), when(opened)].filter(Boolean).join(", ")}</span></Chip>
        <Chip fact icon="absences"><span lang={langOf("subject.absent")}>{t("subject.absent")}</span></Chip>
      </div>
      <div class="none">
        <Icon name="page" size={24} />
        <p lang={langOf("today.page.none")}>{t("today.page.none")}</p>
        <Button icon="plus" lang={langOf("nav.newPage")} onclick={() => newPage({ subjectId: opened.subject?.id })}>{t("nav.newPage")}</Button>
      </div>
    </div>
  </div>
  <Details>
    <h2 class="attendance" lang={langOf("absences.attendance")}>{t("absences.attendance")}</h2>
    <div class="field"><Icon name="absences" /><span class="num">{t("lesson.badge.absent")}, {short(opened.date)}</span></div>
    {#if opened.lesson?.teacher}<div class="field"><Icon name="user" /><span>{opened.lesson.teacher}</span></div>{/if}
    <p class="q small" lang={langOf("absences.catchUp.note")}>{t("absences.catchUp.note")}</p>
    {#if sameDay.length}
      <SectionLabel kind="panel" lang={langOf("absences.sameDay")}>{t("absences.sameDay")}</SectionLabel>
      {#each sameDay as record (record.id)}<ListRow href={link(record)} {@attach offer(() => ofRecord(record))}>{#if record.subject}<SubjectTile subject={record.subject} size={24} />{/if}<span class="grow">{nameOfRecord(record)}<small lang={langOf("today.page.none")}>{t("today.page.none")}</small></span></ListRow>{/each}
    {/if}
    <SectionLabel kind="panel" lang={langOf("tasks.actions")}>{t("tasks.actions")}</SectionLabel>
    <Command icon="trash" danger lang={langOf("lesson.present")} onclick={() => remove(opened)}>{t("lesson.present")}</Command>
  </Details>
{:else}
  <div class="pad" {@attach area(() => (summary?.trackingEnabled ? [command("absences.add", "plus", () => (adding = true))] : []))}>
    <div class="page-top">
      {#if summary?.trackingEnabled}<PlusTile label={t("absences.add")} lang={langOf("absences.add")} onclick={() => (adding = true)} />{/if}
      <h1>{t("settings.absences.title")}</h1>
    </div>
    {#if answer.error ?? found.error ?? rules.error}<Failure error={(answer.error ?? found.error ?? rules.error)!} />{/if}

    {#if answer.data && !summary?.trackingEnabled}
      <div class="none"><Icon name="absences" size={24} /><p>{t("onboarding.absences.off")}</p><Button lang={langOf("absences.track")} onclick={() => trackAbsences(true)}>{t("absences.track")}</Button></div>
    {:else if summary && rules.data}
      <div class="page-tools">
        <Segmented
          tabs
          label={t("settings.absences.title")}
          options={[{ value: "subjects", icon: "list", text: t("tasks.view.subject"), lang: langOf("tasks.view.subject") }, { value: "lessons", icon: "absences", text: t("absences.missed"), lang: langOf("absences.missed"), count: missed.length }]}
          value={view}
          onpick={(value) => goto(resolve(value === "lessons" ? "/absences?view=lessons" : "/absences"), { reset: false })}
        />
        <span class="grow"></span>
        <div class="buttons">
          <span class="period"><Button kind="quiet" icon="settings" data-tip={t("absences.settings")} onclick={openSettings}><span class="hidden">{t("absences.settings")}: </span><span class="num">{t("today.timeRange", formatDate(region(), summary.periodStart, { day: "numeric", month: "short" }), formatDate(region(), summary.periodEnd, { day: "numeric", month: "short", year: "numeric" }))}</span></Button></span>
          <Button kind="primary" lang={langOf("absences.add")} onclick={() => (adding = true)}>{t("absences.add")}</Button>
        </div>
      </div>

      {#if view === "subjects"}
        <div class="numbers num">
          <p lang={langOf("absences.number.missed")}><b>{total}</b>{t("absences.number.missed", total)}</p>
          {#if !isOverall}
          <p lang={langOf("absences.number.reached")}><b>{groups.filter((group) => group.level === "reached").length}</b>{t("absences.number.reached")}</p>
          <p lang={langOf("absences.number.over")}><b>{over.length}</b>{t("absences.number.over")}</p>
          {/if}
        </div>
        {#if over.length}
          <div class="warning">
            <Card>
              <div role="note">
                <Icon name="over" size={20} />
                <span class="grow" lang={langOf("absences.over")}><b>{t("absences.over", nameOf(over[0]), over[0].allowance ?? 0)}{over.length > 1 ? ` ${t("absences.over.more", over.length - 1)}` : ""}</b><span class="q">{t("absences.over.ask")}</span></span>
                <Button lang={langOf("absences.catchUp")} href={resolve("/absences?view=lessons")}>{t("absences.catchUp")}</Button>
              </div>
            </Card>
          </div>
        {/if}
        <ul {@attach arrows}>
          {#each groups as group, index (keyOf(group))}
            {const [icon, words, lang] = $derived(stateOf(group))}
            {const on = $derived(selected === group)}
            <li {@attach offer(() => ofGroup(group))}>
              <button type="button" class={["entry-row", group.level, { selected: on }]} data-cell="{index},0,1,1" aria-current={on ? "true" : undefined} data-tip={idle} {...{ "aria-description": idle }} onclick={() => pick(group)}>
                {#if group.subject}<SubjectTile subject={group.subject} size={34} />{/if}
                <span class="grow"><strong class="cut">{nameOf(group)}</strong><small class="num">{counted(group)}</small></span>
                {#if group.allowance !== null}<span class="limit" aria-hidden="true"><i style:width="{fill(group)}%"></i><u></u></span>{/if}
                {#if !isOverall}<span class="state" {lang}><Icon name={icon} />{words}</span>{/if}
              </button>
            </li>
          {:else}<li class="none"><Character {...states.absencesNone} /><p lang={langOf("absences.empty.none")}>{t("absences.empty.none")}</p></li>{/each}
        </ul>
        {#if groups.some((group) => group.allowance !== null)}<p class="q legend" lang={langOf("absences.bar")}>{t("absences.bar")}</p>{/if}
        {#if summary.untracked}<p class="q legend" lang={langOf("absences.untracked")}>{t("absences.untracked", summary.untracked)}</p>{/if}
        {#if summary.cancelledCount}<p class="q legend" lang={langOf("absences.cancelled")}>{t("absences.cancelled", summary.cancelledCount)}</p>{/if}
      {:else}
        {#each days as day (day.date)}
          <SectionLabel>{upperFirst(region(), dayText(day.date))}{#snippet action()}<span class="tag num">{t("absences.line.missed", day.records.length)}</span>{/snippet}</SectionLabel>
          {#each day.records as record (record.id)}
            <div class="entry-row" {@attach offer(() => ofRecord(record))}>
              {#if record.subject}<SubjectTile subject={record.subject} size={34} />{/if}
              <span class="grow"><strong class="cut">{nameOfRecord(record)}</strong><small class="num">{[when(record), record.lessonType && kindName("lessonType", record.lessonType)].filter(Boolean).join(", ")}</small></span>
              {#if record.isCancelled}
                <!-- It was cancelled after it was marked: it does not count, and the mark can go. -->
                <span class="page"><Icon name="close" />{t("lesson.status.cancelled")}</span>
                <Button lang={langOf("absences.remove")} aria-label="{t('absences.remove')}: {nameOfRecord(record)}, {dayText(record.date)}" onclick={() => clear(record)}>{t("absences.remove")}</Button>
              {:else}
                <span class="page" lang={langOf("today.page.none")}><Icon name="plus" />{t("today.page.none")}</span>
                <Button lang={langOf("absences.catchUp")} href={link(record)} aria-label="{t('absences.catchUp')}: {nameOfRecord(record)}, {dayText(record.date)}">{t("absences.catchUp")}</Button>
              {/if}
            </div>
          {/each}
        {/each}
        {#if found.data && !days.length}<div class="none"><Character {...states.absencesNone} /><p lang={langOf("absences.empty.none")}>{t("absences.empty.none")}</p></div>{/if}
        {#if dayCount > shownDays}<div class="more"><Button kind="quiet" icon="down" lang={langOf("subject.lessons.earlier")} onclick={() => (shownDays += 20)}>{t("subject.lessons.earlier")}</Button></div>{/if}
      {/if}
    {/if}
  </div>
  {#if summary?.trackingEnabled && rules.data && selected}
    {const [icon, words, lang] = $derived(stateOf(selected))}
    <Details>
      <div class="top">{#if selected.subject}<SubjectTile subject={selected.subject} size={40} />{/if}<div class="grow"><h2>{nameOf(selected)}</h2><span class="q num">{counted(selected)}</span></div></div>
      {#if !isOverall}<p class={["verdict", selected.level]} {lang}><Icon name={icon} />{words}</p>{/if}
      {#each ofSelected.slice(0, 6) as record (record.id)}<a class="field" href={resolve(`/absences?view=lessons&record=${record.id}`)} {@attach offer(() => ofRecord(record))}><Icon name="calendar" /><span class="num">{short(record.date)}</span></a>{/each}
      {#if !isOverall}
      <h3 lang={langOf("absences.limit")}>{t("absences.limit")}</h3>
      <div class="field"><Icon name="priority" /><span class="grow num" lang={langOf("absences.state.noLimit")}>{selected.allowance === null ? t("absences.state.noLimit") : t("absences.line.count", selected.allowance)}</span><button type="button" class="link" lang={langOf("absences.limit.change")} onclick={() => openLimit(selected)}>{t("absences.limit.change")}</button></div>
      <p class="q small" lang={langOf("absences.limit.note")}>{t("absences.limit.note")}</p>
      {/if}
      <h3 lang={langOf("tasks.actions")}>{t("tasks.actions")}</h3>
      <Command icon="check" reason={t("soon.excused")} lang={langOf("absences.excuse")}>{t("absences.excuse")}</Command>
      <Command icon="page" reason={t("soon.export")} lang={langOf("absences.export")}>{t("absences.export")}</Command>
    </Details>
  {/if}
{/if}
{#if limiting?.group.subject}<AbsenceLimit name={nameOf(limiting.group)} subjectId={limiting.group.subject.id} lessonType={limiting.group.lessonType} allowance={limiting.group.allowance} own={limiting.own} onclose={() => (limiting = undefined)} />{/if}
{#if settings && summary}<AbsenceSettings opened={settings} from={summary.periodStart} to={summary.periodEnd} onclose={() => (settings = undefined)} />{/if}
{#if adding && today}<AbsenceDialog {today} {now} onclose={() => (adding = false)} />{/if}

<style>
  .period { font-size: 13px; margin-right: 4px; }
  .numbers { display: flex; flex-wrap: wrap; gap: 8px 34px; margin: 2px 0 18px; }
  .numbers p { font-size: 13px; color: var(--pencil); }
  .numbers b { display: block; font-size: 26px; font-weight: 700; letter-spacing: -0.03em; color: var(--text); line-height: 1.25; }
  .warning { margin-bottom: 10px; }
  .warning [role="note"] { display: flex; flex-wrap: wrap; gap: 12px; align-items: center; padding: 13px 16px; }
  .warning [role="note"] > :global(svg) { color: var(--red); }
  .warning b { font-weight: 600; display: block; }
  .warning .grow { min-width: min(200px, 100%); }

  .limit { width: 150px; height: 8px; border-radius: 4px; background: var(--sel); position: relative; flex: none; }
  .limit i { display: block; height: 100%; border-radius: 4px; background: var(--edge); }
  .reached .limit i { background: var(--changed); }
  .exceeded .limit i { background: var(--red); }
  .limit u { position: absolute; left: 50%; top: -4px; height: 16px; width: 2px; border-radius: 1px; background: var(--text); }
  .state { width: 172px; display: flex; align-items: center; gap: 7px; font-size: 13px; color: var(--pencil); flex: none; }
  .reached .state { color: var(--changed); font-weight: 600; }
  .exceeded .state { color: var(--red); font-weight: 600; }
  /* On a selected row the words take the text colour, the sign keeps its own (docs/DESIGN_SYSTEM.md §9.1). */
  .reached .state > :global(svg) { color: var(--changed); }
  .exceeded .state > :global(svg) { color: var(--red); }
  .entry-row.selected .state { color: var(--text); }
  .legend { font-size: 13px; margin-top: 14px; }

  .page { display: flex; align-items: center; gap: 7px; font-size: 13px; color: var(--pencil); width: 132px; flex: none; }
  .more { margin: 14px -8px 0; }
  .paper { background: var(--paper); border-radius: 24px; box-shadow: 0 0 0 1px var(--line), var(--lift); padding: 18px 40px 26px; margin-top: 4px; }
  .paper h1 { font-size: 32px; font-weight: 700; letter-spacing: -0.035em; margin: 6px 0 12px; line-height: 1.2; overflow-wrap: anywhere; }
  .none { display: grid; justify-items: center; gap: 10px; padding: 48px 16px; text-align: center; color: var(--pencil); }

  h2 { font-size: 16px; overflow-wrap: anywhere; }
  .attendance { margin-bottom: 6px; }
  h3 { font-size: 14px; margin: 20px 0 4px; }
  .top { display: flex; gap: 12px; align-items: center; margin-bottom: 12px; }
  .verdict { display: flex; align-items: center; gap: 8px; font-size: 13.5px; font-weight: 600; margin-bottom: 12px; color: var(--pencil); }
  .verdict.exceeded { color: var(--red); }
  .verdict.reached { color: var(--changed); }
  .field { display: flex; align-items: center; gap: 10px; min-height: 29px; }
  .field > :global(svg) { color: var(--pencil); }
  a.field:hover { text-decoration: underline; text-underline-offset: 3px; }
  .small { font-size: 12.5px; margin-top: 6px; }

  @media (max-width: 1179px) { .limit { width: 90px; } .state { width: 180px; } .paper { padding: 14px 26px 22px; } .paper h1 { font-size: 27px; } }
  @media (max-width: 599px) { .limit { display: none; } .state, .page { width: auto; } .paper { padding: 12px 16px 18px; } .paper h1 { font-size: 22px; } }
</style>
