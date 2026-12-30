<script lang="ts" generics="T extends string">
  /**
   * One of a few values. The boxed control is a radio group: the arrows choose. `tabs` is the view switch above a page:
   * the arrows only move, Enter or Space chooses.
   */
  let { label, options, value, tabs = false, onpick }: {
    label: string;
    options: { value: T; text: string; lang?: string }[];
    value: T;
    tabs?: boolean;
    onpick: (value: T) => void;
  } = $props();

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step || event.altKey || event.ctrlKey || event.metaKey) return;
    const buttons = [...event.currentTarget.querySelectorAll("button")];
    const to = (buttons.indexOf(document.activeElement as HTMLButtonElement) + step + buttons.length) % buttons.length;
    event.preventDefault();
    buttons[to].focus();
    if (!tabs) onpick(options[to].value);
  }
</script>

<div class={tabs ? "tabs" : "box"} role={tabs ? "tablist" : "radiogroup"} tabindex="-1" aria-label={label} {onkeydown}>
  {#each options as option (option.value)}
    {const on = $derived(option.value === value)}
    <button type="button" class={{ on }} lang={option.lang} role={tabs ? "tab" : "radio"} aria-selected={tabs ? on : undefined} aria-checked={tabs ? undefined : on} tabindex={on ? 0 : -1} onclick={() => onpick(option.value)}><span data-text={option.text}>{option.text}</span></button>
  {/each}
</div>

<style>
  div { display: inline-flex; flex-wrap: wrap; max-width: 100%; }
  button { display: inline-flex; align-items: center; justify-content: center; gap: 6px; font-weight: 500; white-space: nowrap; background: none; border: 0; min-height: 0; }
  /* The bold form takes its width in advance, so that choosing moves nothing. */
  span { display: grid; justify-items: center; }
  span::after { content: attr(data-text) / ""; font-weight: 600; height: 0; overflow: hidden; visibility: hidden; }
  .on { font-weight: 600; }
  .box { padding: 3px; border-radius: 17px; background: var(--sel); }
  .box button { height: 26px; min-width: 32px; padding: 0 11px; border-radius: 13px; }
  .box button:hover { background: var(--hover); }
  .box .on, .box .on:hover { background: var(--seg-on); box-shadow: 0 1px 3px rgba(20, 30, 70, 0.16); }
  .tabs { gap: 2px; margin: 0 0 14px -4px; }
  .tabs button { height: 32px; padding: 0 13px; border-radius: 16px; color: var(--pencil); }
  .tabs button:hover { background: var(--hover); color: var(--text); }
  .tabs .on, .tabs .on:hover { background: var(--sel); color: var(--text); }
  button:active { background: var(--pressed); }
  @media (forced-colors: active) { .on { outline: 2px solid Highlight; } }
</style>
