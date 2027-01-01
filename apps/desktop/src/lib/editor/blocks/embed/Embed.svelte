<script lang="ts">
  import { flushSync, untrack } from "svelte";
  import { langOf, t } from "../../../i18n/index.svelte";
  import { motionNow } from "../../../shell/motion.svelte";
  import { remembered, shell } from "../../../shell/shell.svelte";
  import Button from "../../../ui/Button.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import { apply } from "../../actions.ts";
  import { embedOf } from "../../embed.ts";
  import { openAddress } from "../../open.ts";
  import { HEIGHT, set } from "./change.ts";
  import { Frame, frames } from "./frames.svelte.ts";
  import type { Shown } from "./view.svelte.ts";

  /** A website or online video: its card, or the page itself in a frame (DESIGN_SYSTEM §8.26). */
  let { shown }: { shown: Shown } = $props();
  // svelte-ignore state_referenced_locally (a view belongs to one note)
  const { note } = shown;
  const embed = $derived(embedOf(shown.attrs));
  const id = $derived((shown.attrs.blockId as string | null) ?? "");
  const kind = $derived(t(embed?.player ? "editor.embed.video" : "editor.block.embedBlock"));
  const name = $derived(embed ? `${kind}: ${embed.title}${embed.title === embed.host ? "" : `, ${embed.host}`}` : t("editor.embed.broken"));
  const isPlayer = $derived(!!embed?.player);
  const src = $derived(embed?.player?.src ?? embed?.href);

  let root = $state<HTMLElement>();
  let box = $state<HTMLElement>();
  let isOnline = $state(navigator.onLine);
  /** In a closed toggle nothing plays on. */
  let isFolded = $state(false);
  /** The visible part of the note. */
  let room = $state(innerHeight);
  /** "Load" was pressed; until the note is left. */
  let isAllowed = $state(remembered("embedsOnClick") !== "yes");
  let isClosed = $state(false);
  let loaded = $state<string>();
  const isPage = $derived(!!note && !!embed && shown.attrs.view === "frame" && !embed.isLocal);
  const isFrame = $derived(isPage && isOnline && isAllowed);
  const isLoading = $derived(isFrame && loaded !== src);
  const reason = $derived(isPage ? isClosed && !isAllowed && "closed" : note?.embeds.reasons.get(id));
  const isChecking = $derived(!!note?.embeds.checking.has(id));

  let frame = $state.raw<Frame>();
  $effect(() => {
    if (!box || !isFrame) return;
    const made = new Frame(box, isPlayer, leave, close);
    frame = made;
    const remove = frames.add(made);
    return () => {
      remove();
      frame = undefined;
    };
  });
  $effect(() => {
    if (!root || !note) return;
    let scroller: HTMLElement | null = null;
    const observer = new ResizeObserver(() => {
      isFolded = !root?.offsetWidth;
      // The editor puts a block into the page only after it was made.
      if (!scroller && (scroller = root!.closest<HTMLElement>(".scroll"))) observer.observe(scroller);
      room = scroller?.clientHeight ?? innerHeight;
    });
    observer.observe(root);
    const line = () => (isOnline = navigator.onLine);
    addEventListener("online", line);
    addEventListener("offline", line);
    return () => {
      observer.disconnect();
      removeEventListener("online", line);
      removeEventListener("offline", line);
    };
  });

  /** It kept taking the focus: its card stays, and "Load" brings it back. */
  function close() {
    [isAllowed, isClosed] = [false, true];
    flushSync();
  }
  /** Selects the block, which is where the keyboard goes on after the website. */
  function leave() {
    const pos = shown.pos?.();
    const { editor } = note!;
    if (pos === undefined || !editor) return;
    editor.commands.setNodeSelection(pos);
    editor.view.focus();
    if (frame) frames.left(frame, editor.view.dom);
  }
  /** Enter on the selected block. */
  export function enter(): boolean {
    if (frame && !isFolded) frames.enter(frame);
    else if (embed) void openAddress(embed.href);
    return true;
  }
  const write = (values: Parameters<typeof set>[1]) => {
    const pos = shown.pos?.();
    if (pos !== undefined && note?.editor && !note.locked) apply(note.editor, set(pos, values));
  };
  function menu(at: HTMLElement | MouseEvent) {
    const pos = shown.pos?.();
    if (pos === undefined || !note?.editor || note.locked) return;
    note.editor.commands.setNodeSelection(pos);
    const { left, right, top, bottom } = at instanceof MouseEvent ? { left: at.clientX, right: at.clientX, top: at.clientY, bottom: at.clientY } : at.getBoundingClientRect();
    note.ask = { kind: "block", pos, box: { left, right, top, bottom }, isStart: at instanceof MouseEvent };
  }
  function oncontextmenu(event: MouseEvent) {
    if (!note) return;
    event.preventDefault();
    event.stopPropagation();
    menu(event);
  }

  // The height: the stored one, never higher than can be scrolled past.
  const most = $derived(Math.max(HEIGHT.least, Math.min(HEIGHT.most, room - 96)));
  const stored = $derived(Number.isFinite(shown.attrs.height) ? Math.min(HEIGHT.most, Math.max(HEIGHT.least, shown.attrs.height as number)) : undefined);
  let pulled = $state<number>();
  const height = $derived(pulled ?? stored ?? (embed?.player ? undefined : HEIGHT.usual));
  let start: { y: number; height: number } | undefined;
  const bounded = (value: number) => Math.round(Math.min(most, Math.max(HEIGHT.least, value)));
  function grip(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button || !box || note?.locked) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    start = { y: event.clientY, height: box.offsetHeight };
  }
  function pull(event: PointerEvent) {
    if (start && !event.buttons) drop(true); // let go where nobody saw it
    else if (start) pulled = bounded(start.height + event.clientY - start.y);
  }
  /** Written once, at the end. (The block itself can be dragged: a prevented mousedown keeps the browser from doing that here.) */
  function drop(isKept: boolean) {
    const value = pulled;
    start = pulled = undefined;
    if (isKept && value !== undefined) write({ height: value });
  }
  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: HEIGHT.step, ArrowUp: -HEIGHT.step }[event.key];
    if (event.key === "Escape") {
      if (start) drop(false);
      else leave();
    } else if (step && box) write({ height: bounded(box.offsetHeight + step) });
    else return;
    event.preventDefault();
    event.stopPropagation();
  }

  /** The page unrolls out of the line of its link. The block itself is there at once; only its picture moves. */
  $effect(() => {
    if (!root || !note || !id || note.embeds.landing !== id) return;
    note.embeds.landing = undefined;
    const easing = getComputedStyle(root).getPropertyValue("--move");
    const [element, motion] = [root, untrack(motionNow)];
    const moving = element.animate([{ height: "30px", overflow: "clip" }, { height: `${element.offsetHeight}px`, overflow: "clip" }], { duration: motion === "faster" ? 320 : 500, easing });
    return () => moving.cancel();
  });
  function arrived() {
    loaded = src;
  }
  // Something may take for ever in a page that can be read long ago.
  $effect(() => {
    if (!isLoading || isFolded) return;
    const late = setTimeout(arrived, 4_000);
    return () => clearTimeout(late);
  });
  /** Only the selected block is on the way of Tab. */
  const stop = $derived(shown.isSelected ? 0 : -1);
  /** The words before and behind the host. */
  const wants = $derived(t("editor.embed.wants", "\u0000").split("\u0000"));
  const more = $derived(t("editor.embed.more"));
</script>

<!-- Cut at its start: the end of a host says whose it is. -->
{#snippet siteOf(host: string, isBold = false)}<span class={["whose", { bold: isBold }]}><bdi dir="ltr">{host}</bdi></span>{/snippet}
{#snippet words(key: string)}<span lang={langOf(key)}>{t(key)}</span>{/snippet}

<div class="whole" role="group" aria-label={name} {...{ "aria-description": frame?.isInside ? `${t("editor.embed.way")} ${t("editor.embed.way.other")}` : undefined }} bind:this={root} {oncontextmenu}>
  {#if !embed}
    <div class="plate face">
      <span class="wrong"><Icon name="link" size={20} /></span>
      <span class="grow"><b lang={langOf("editor.embed.broken")}>{t("editor.embed.broken")}</b><small class="cut" dir="ltr">{String(shown.attrs.url ?? "")}</small></span>
      {#if shown.attrs.url}<Button tabindex={stop} lang={langOf("editor.embed.copy")} onclick={() => navigator.clipboard.writeText(String(shown.attrs.url)).catch(() => {})}>{t("editor.embed.copy")}</Button>{/if}
    </div>
  {:else if isFrame}
    <div class={["plate", "page", { entered: frame?.isInside }]}>
      <div class="head">
        <Icon name={embed.player ? "video" : "globe"} />
        {#if frame?.wanted}
          <span class="grow wants"><span class="cut">{wants[0]}</span>{@render siteOf(new URL(frame.wanted).host, true)}<span class="cut">{wants[1]}</span></span>
          <Button tabindex={stop} lang={langOf("editor.embed.allow")} onclick={() => { void openAddress(frame!.wanted!); frame!.wanted = undefined; }}>{t("editor.embed.allow")}</Button>
          <Button kind="quiet" tabindex={stop} lang={langOf("editor.embed.deny")} onclick={() => (frame!.wanted = undefined)}>{t("editor.embed.deny")}</Button>
        {:else if frame?.isInside}
          <span class="grow cut"><b lang={langOf("editor.embed.inside")}>{t("editor.embed.inside")}</b> {@render words("editor.embed.way")}</span>
          <Button kind="quiet" tabindex={-1} lang={langOf("editor.embed.leave")} onclick={leave}>{t("editor.embed.leave")}</Button>
        {:else}
          {#if embed.title === embed.host}{@render siteOf(embed.host, true)}{:else}<b class="cut title"><bdi>{embed.title}</bdi></b><span class="host">{@render siteOf(embed.host)}</span>{/if}
          {#if isLoading}<i class="turning" aria-hidden="true"></i>{/if}
          <span class="grow"></span>
          <button type="button" class="out" tabindex={stop} aria-label={t("editor.embed.browser")} data-tip={embed.href} onclick={() => openAddress(embed.href)}><Icon name="out" /><span lang={langOf("editor.embed.browser")}>{t("editor.embed.browser")}</span></button>
          <Button kind="icon" icon="linkCard" tabindex={stop} label={t("editor.embed.asCard")} lang={langOf("editor.embed.asCard")} onclick={() => write({ view: "card" })} />
          <Button kind="icon" icon="more" tabindex={stop} label={more} aria-haspopup="menu" onclick={(event: MouseEvent) => menu(event.currentTarget as HTMLElement)} />
        {/if}
      </div>
      <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events (it only decides who gets the pointer; Enter on the block is the way for the keyboard) -->
      <div class={["box", { auto: height === undefined, coming: isLoading }]} style:height={height === undefined ? undefined : `${height}px`} style:max-height="{most}px" bind:this={box}
        onclick={() => frame && frames.press(frame)}
        onpointermove={(event) => frame && !event.buttons && event.pointerType === "mouse" && (frame.isOpen = true)}
        onpointerup={(event) => frame && event.pointerType !== "mouse" && (frame.isOpen = true)}>
        {#if !isFolded && !shell.isHidden}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (the way out of the website, only while the focus is in it) -->
          <span class="edge" tabindex={frame?.isInside ? 0 : undefined} onfocus={leave}></span>
          {#key src}
            <iframe
              title={name}
              sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-presentation"
              allow="{embed.player ? 'fullscreen; ' : ''}picture-in-picture; encrypted-media"
              referrerpolicy="strict-origin-when-cross-origin"
              loading="lazy"
              tabindex="-1"
              class={{ open: frame?.isOpen }}
              {src}
              onload={arrived}
            ></iframe>
          {/key}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (as above) -->
          <span class="edge" tabindex={frame?.isInside ? 0 : undefined} onfocus={leave}></span>
        {/if}
        {#if frame?.isUnder}<div class="veil"><b lang={langOf("editor.embed.drop")}>{t("editor.embed.drop")}</b>{@render words("editor.embed.drop.text")}</div>{/if}
      </div>
      {#if !note?.locked}
        <div class={["pull", { held: pulled !== undefined }]} data-own role="slider" tabindex={stop} aria-orientation="vertical" aria-label={t("editor.embed.height")} aria-valuemin={HEIGHT.least} aria-valuemax={most} aria-valuenow={height ?? box?.offsetHeight ?? HEIGHT.usual} aria-valuetext="{height ?? box?.offsetHeight ?? HEIGHT.usual} px"
          onmousedown={(event) => event.preventDefault()} onpointerdown={grip} onpointermove={pull} onpointerup={() => drop(true)} onpointercancel={() => drop(false)} onlostpointercapture={() => drop(true)} {onkeydown}></div>
      {/if}
      {#if pulled !== undefined}<span class="pixels num" aria-hidden="true">{pulled} px</span>{/if}
    </div>
  {:else}
    <div class="plate face">
      <span class="sign"><Icon name={embed.player ? "video" : "globe"} size={22} /></span>
      <button type="button" class="grow open" tabindex={stop} data-tip={embed.href} aria-label="{name}. {t('editor.embed.open')}" onclick={() => openAddress(embed.href)}>{#if embed.title === embed.host}{@render siteOf(embed.host, true)}{:else}<b><bdi>{embed.title}</bdi></b>{/if}<small class="address" dir="ltr">{@render siteOf(embed.host)}<span class="cut">{embed.path}</span></small></button>
      {#if isChecking}<span class="state"><i class="turning" aria-hidden="true"></i>{@render words("editor.embed.checking")}</span>
      {:else if isPage && !isOnline}<span class="state tag" role="status"><Icon name="offline" size={15} />{@render words("editor.embed.offline")}</span>
      {:else if isPage}<span class="above"><Button tabindex={stop} lang={langOf("editor.embed.load")} onclick={() => (isAllowed = true)}>{t("editor.embed.load")}</Button></span>
      {:else}<span class="state"><Icon name="out" /></span>{/if}
      {#if note}<span class="above"><Button kind="icon" icon="more" tabindex={stop} label={more} aria-haspopup="menu" onclick={(event: MouseEvent) => menu(event.currentTarget as HTMLElement)} /></span>{/if}
    </div>
    {#if reason && !isChecking}
      <p><Icon name="info" />{@render words(`editor.embed.${reason}`)}{#if reason === "noAnswer"}<button type="button" class="link" tabindex={stop} lang={langOf("editor.embed.asPage")} onclick={() => note!.embeds.showPage(shown.pos!()!)}>{t("editor.embed.asPage")}</button>{/if}</p>
    {/if}
  {/if}
</div>

<style>
  .whole { container: embed / inline-size; white-space: normal; line-height: 1.4; font-size: 14px; user-select: none; }
  .plate { position: relative; background: var(--card); border-radius: 14px; box-shadow: 0 0 0 1px var(--line2), var(--lift); }
  b { font-weight: 600; }
  small { display: block; font-size: 13px; color: var(--pencil); }

  .face { display: flex; align-items: center; gap: 13px; min-height: 66px; padding: 10px 8px 10px 14px; transition: box-shadow 0.12s ease; }
  .face:hover { box-shadow: 0 0 0 1px var(--line2), var(--pop); }
  .sign { width: 46px; height: 46px; border-radius: 12px; display: grid; place-items: center; background: var(--nested); color: var(--ink); flex: none; }
  .wrong { color: var(--red); display: grid; }
  .open { cursor: pointer; outline-offset: 4px; border-radius: 6px; }
  /* The whole card opens it; what lies above has its own meaning. */
  .open::after { content: ""; position: absolute; inset: 0; border-radius: 14px; }
  .open b { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; font-size: 15px; overflow-wrap: anywhere; }
  .face .grow > b { font-size: 15px; }
  .above { position: relative; display: grid; }
  .state { display: flex; align-items: center; gap: 7px; font-size: 13px; color: var(--pencil); white-space: nowrap; }
  .tag { height: 26px; padding: 0 9px; border-radius: 13px; background: var(--nested); }
  p { display: flex; align-items: center; gap: 8px; margin: 9px 3px 0; font-size: 13px; color: var(--pencil); flex-wrap: wrap; }
  p :global(svg) { flex: none; }
  p .link { cursor: pointer; }

  .head { display: flex; align-items: center; gap: 8px; height: 44px; padding: 0 7px 0 14px; border-bottom: 1px solid var(--line); }
  .head > :global(svg) { color: var(--pencil); }
  .title { flex: 0 1 auto; }
  .host { display: flex; flex: 0 1 auto; max-width: 40%; min-width: 0; font-size: 13px; color: var(--pencil); }
  .whose { direction: rtl; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: left; }
  .bold { font-weight: 600; }
  .face .bold { display: block; max-width: max-content; font-size: 15px; }
  /* The path gives way first. */
  .address { display: flex; }
  .address > .cut { flex: 0 1 auto; flex-shrink: 1000; }
  .wants { display: flex; gap: 4px; }
  .wants > .cut { flex: 0 1 auto; flex-shrink: 1000; }
  .head > .grow:empty { flex: 1 0 0; }
  .out { display: flex; align-items: center; gap: 8px; height: 30px; padding: 0 9px; border-radius: 9px; font-size: 13px; color: var(--pencil); white-space: nowrap; flex: none; }
  .out:hover { background: var(--hover); color: var(--text); }
  @container embed (max-width: 599px) { .out > span { display: none; } .head { gap: 4px; } .head > :global(svg) { margin-inline-end: 4px; } }

  .box { position: relative; background: var(--nested); border-radius: 0 0 14px 14px; overflow: clip; }
  .auto { aspect-ratio: 16 / 9; }
  iframe { display: block; width: 100%; height: 100%; border: 0; background: #fff; color-scheme: light; transition: opacity 0.2s ease; pointer-events: none; }
  .open:is(iframe) { pointer-events: auto; }
  .coming iframe { opacity: 0; }
  .edge { position: absolute; width: 1px; height: 1px; outline: 0; }
  /* Over the page, without taking the pointer. */
  .entered .box::after { content: ""; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 2px var(--ink); pointer-events: none; }
  .veil { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 4px; text-align: center; background: color-mix(in srgb, var(--card) 94%, transparent); pointer-events: none; animation: veil 0.12s ease; }
  .veil b { font-size: 15px; }
  @keyframes veil { from { opacity: 0; } }

  /* A lying pill in the middle of the lower edge; what takes the pointer is larger. */
  .pull { position: absolute; left: calc(50% - 40px); bottom: -14px; width: 80px; height: 28px; cursor: ns-resize; touch-action: none; opacity: 0; transition: opacity 0.12s ease; outline: 0; z-index: 1; }
  .pull::after { content: ""; position: absolute; inset: 9px 12px; border-radius: 6px; background: var(--btn); box-shadow: 0 0 0 2px #fff, 0 1px 5px 1px rgba(10, 14, 40, 0.45); }
  .page:hover .pull, .held, .pull:focus-visible, :global(.ProseMirror-selectednode) .pull { opacity: 1; }
  .entered .pull { display: none; }
  .pull:focus-visible::after { outline: 2px solid var(--ink); outline-offset: 4px; }
  .pixels { position: absolute; right: 14px; bottom: 14px; height: 28px; padding: 0 11px; border-radius: 14px; background: var(--btn); color: var(--on-btn); font-size: 13px; font-weight: 600; line-height: 28px; pointer-events: none; }

  @media (forced-colors: active) { .plate { border: 1px solid; } .pull::after { background: ButtonText; } }
  /* On paper a page is what the card says of it. */
  @media print { .box, .pull, .out, .head :global(button) { display: none; } }
</style>
