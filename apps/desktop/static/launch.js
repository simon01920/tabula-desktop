// Before the first paint, and long before the app: the look and the language chosen in the settings
// (lib/shell/theme.svelte.ts and lib/i18n keep them), and the start of the launch animation.
(function () {
  const root = document.documentElement;
  const stored = (key) => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null; // no storage: as the system
    }
  };
  const theme = stored("theme");
  if (theme === "light" || theme === "dark") root.dataset.theme = theme;
  root.classList.toggle("solid", stored("material") === "solid");
  // lib/shell/motion.svelte.ts has the same rule, and follows the changes.
  const motion = stored("shell.motion");
  root.dataset.motion = matchMedia("(prefers-reduced-motion: reduce)").matches ? "none" : ["faster", "none"].includes(motion) ? motion : "default";

  // "Loading…" from the mobile catalogue (shell.loading), by the rule of lib/i18n/core.ts; a test compares both.
  const loading = {
    en: "Loading…",
    cs: "Načítání…",
    de: "Wird geladen …",
    fr: "Chargement…",
    hu: "Betöltés…",
    ja: "読み込み中…",
    pl: "Ładowanie…",
    ro: "Se încarcă…",
    sk: "Načítava sa…",
    sr: "Учитавање…",
    "sr-Latn": "Učitavanje…",
    uk: "Завантаження…",
    "zh-Hans": "正在载入…",
  };
  const known = (name) => Object.hasOwn(loading, name);
  const pick = (tag) => {
    const { language, script } = new Intl.Locale(tag).maximize();
    const name = language === "sr" && script === "Latn" ? "sr-Latn" : language === "zh" ? `zh-${script}` : language;
    return known(name) ? name : undefined;
  };
  const chosen = stored("locale");
  const locale = known(chosen) ? chosen : (navigator.languages.map(pick).find(Boolean) ?? "en");
  root.lang = locale;
  // The window appears later than this.
  document.addEventListener("DOMContentLoaded", () => document.querySelector("#launch .mark")?.setAttribute("aria-label", loading[locale]));

  // Words under the mark when it takes long. English stands in for the languages that have none yet.
  const words = {
    en: {
      local: ["Sharpening pencils…", "Finding the right page…", "This is taking longer than usual…", "Smoothing out dog-eared corners…", "Packing the school bag…", "Putting the timetable on the desk…", "Still on it…"],
      remote: ["Waiting for the network…", "Still syncing…", "This is taking longer than usual…", "The network is taking its time…", "Still on it…"],
      slow: "Your data has not opened yet. You can wait or try again.",
      failed: "Your data could not be opened.",
      offline: "The network is not answering. You can go on with the data on this computer.",
      again: "Try again",
      goOn: "Continue offline",
      anyway: "Open anyway",
      close: "Close",
      quit: "Quit Tabula",
      // After the reason: what the student can do.
      storageDamaged: "The data file is damaged. Tabula has not changed it: keep it, restart the computer and try again.",
      storageMissing: "If it was moved, or a cloud folder is still syncing, put it back and try again.",
      storageInUse: "Tabula is probably running a second time on this computer, perhaps for another user. Close it there and try again.",
      storageNewer: "Install the newest Tabula, then open it again.",
      storageOlderFile: "It was probably replaced by an old copy. Put the newer file back and try again.",
      storageUnavailable: "Check that the disk is connected and has free space, then try again.",
    },
    sk: {
      local: ["Strúhame ceruzky…", "Hľadáme správnu stranu…", "Trvá to dlhšie ako zvyčajne…", "Vyrovnávame oslie uši…", "Balíme školskú tašku…", "Kladieme rozvrh na lavicu…", "Stále na tom pracujeme…"],
      remote: ["Čakáme na sieť…", "Ešte synchronizujeme…", "Trvá to dlhšie ako zvyčajne…", "Sieť si dáva načas…", "Stále na tom pracujeme…"],
      slow: "Vaše údaje sa ešte neotvorili. Môžete počkať alebo to skúsiť znova.",
      failed: "Vaše údaje sa nepodarilo otvoriť.",
      offline: "Sieť neodpovedá. Môžete pokračovať s údajmi v tomto počítači.",
      again: "Skúsiť znova",
      goOn: "Pokračovať offline",
      anyway: "Otvoriť aj tak",
      close: "Zavrieť",
      quit: "Ukončiť Tabulu",
      storageDamaged: "Dátový súbor je poškodený. Tabula ho nezmenila: ponechajte ho, reštartujte počítač a skúste to znova.",
      storageMissing: "Ak ste ho presunuli alebo sa cloudový priečinok ešte synchronizuje, vráťte ho a skúste to znova.",
      storageInUse: "Tabula je v tomto počítači asi spustená ešte raz, možno u iného používateľa. Zavrite ju tam a skúste to znova.",
      storageNewer: "Nainštalujte najnovšiu Tabulu a znova ju otvorte.",
      storageOlderFile: "Asi ho nahradila stará kópia. Vráťte novší súbor a skúste to znova.",
      storageUnavailable: "Skontrolujte, či je disk pripojený a má voľné miesto, a skúste to znova.",
    },
  };
  const said = words[locale] ?? words.en;
  const [FIRST, EVERY] = [1500, 3000];
  let isRemote = false;
  let goOn = () => {};
  let failure;
  let turn = 0; // of the clock: the fourth, after 10.5 s, offers the way out
  let next = 0;
  let spoken = "";
  let help = "";
  let timer = 0;
  /** The old words fade out over the new ones. Only the new ones are read out. */
  const put = (where, text, lang = said === words.en ? "en" : "") => {
    const box = document.querySelector("#launch " + where);
    for (const old of [...box.children]) {
      old.className = "out";
      setTimeout(() => old.remove(), 300);
    }
    const span = document.createElement("span");
    span.textContent = text;
    if (lang) span.lang = lang;
    box.append(span);
  };
  const offer = (kind) => {
    if (kind === help) return;
    help = kind;
    root.classList.toggle("launch-offline", kind !== "slow");
    put(".what", said[kind]);
    if (failure) {
      // For these two the general sentence is all that the app's own text says.
      if (!["storageDamaged", "storageUnavailable"].includes(failure.code)) put(".why", failure.reason, failure.lang);
      put(".do", said[failure.code] ?? said.storageUnavailable);
    }
    const way = (name, run) => {
      const button = document.createElement("button");
      button.textContent = said[name];
      if (said === words.en) button.lang = "en";
      button.onclick = run;
      return button;
    };
    document.querySelector("#launch .ways").replaceChildren(
      ...(kind === "failed" ? [way("again", failure.retry)] : kind === "offline" ? [way("goOn", goOn)] : [way("again", () => location.reload()), way("anyway", goOn)]),
      // It covers the title bar with its buttons. Without its data the app ends then (src-tauri/src/lib.rs).
      way(kind === "failed" ? "quit" : "close", () => window.__TAURI_INTERNALS__?.invoke("plugin:window|close", { label: "main" })),
    );
  };
  const speak = () => {
    root.classList.add("launch-long"); // the character comes with the first words
    if (++turn === 4) offer(isRemote ? "offline" : "slow");
    else {
      const lines = said[isRemote ? "remote" : "local"];
      if (lines[next % lines.length] === spoken) next++;
      spoken = lines[next++ % lines.length];
      put(".line", spoken);
    }
    timer = setTimeout(speak, EVERY);
  };
  const wait = (remote, run) => {
    if (remote !== isRemote) next = 0;
    [isRemote, goOn] = [remote, run];
  };
  // For lib/shell/launch.ts, which knows what is waited for.
  window.launchScreen = {
    slow(remote, run) {
      wait(remote, run);
      if (help && help !== "failed") offer(remote ? "offline" : "slow");
    },
    failed(remote, run, why) {
      if (help === "failed") return;
      wait(remote, run);
      failure = why;
      clearTimeout(timer);
      timer = -1; // also when the window is not shown yet
      root.classList.add("launch-still"); // nothing is loading any more
      for (const name of ["role", "aria-label"]) document.querySelector("#launch .mark")?.removeAttribute(name);
      offer(remote ? "offline" : "failed");
    },
    stop() {
      clearTimeout(timer);
      timer = -1;
    },
  };

  // The page runs while the window is still hidden (src-tauri/src/lib.rs), so the swipe waits until it can be seen: until
  // the window is shown, and then for two frames in step, but not for long: on the very first start on a computer the
  // web view stands still for half a second while it prepares the blur, and waiting that out costs more than it gives.
  let last = 0;
  let from = 0;
  const frame = (now) => {
    from ||= now;
    timer ||= setTimeout(speak, FIRST);
    if ((last && now - last < 40) || now - from > 100) root.classList.add("launch-go");
    else {
      last = now;
      requestAnimationFrame(frame);
    }
  };
  addEventListener("launch-shown", () => requestAnimationFrame(frame), { once: true });
  // In a browser, for development, nobody tells.
  if (!("__TAURI_INTERNALS__" in window)) requestAnimationFrame(frame);
  document.addEventListener("animationend", (event) => {
    if (event.animationName === "launch-swipe") root.classList.add("launch-swiped");
  });
})();
