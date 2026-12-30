// What an update status shows: the foot line, the popover, the line in the settings (docs/specs/UPDATES.md §6). Pure, so
// that every state can be tested without the app.
import type { UpdateStatus } from "../bindings/UpdateStatus";
import type { IconName } from "../ui/icons";

/** A text key and its arguments. */
export type Words = [key: string, ...args: string[]];
export type Act = "close" | "later" | "download" | "restart" | "check" | "page";
export type Choice = { text: string; act: Act; isPrimary?: boolean };
export type Sign = IconName | "dot" | "spin";
export type Foot = {
  key: string;
  sign: Sign;
  /** The settings button, and the sidebar's while it is closed, get the dot. */
  isAsking: boolean;
  /** 0 to 1. */
  progress?: number;
};
export type Notice = {
  title: Words;
  text?: Words;
  /** The first three lines of the notes. */
  hasNotes?: boolean;
  /** Why it did not come by itself. */
  why?: Words;
  progress?: number;
  link?: "all" | "fixed" | "means";
  isSaved?: boolean;
  /** An attempt to install came back: said below, everything else as before. */
  setback?: Words;
  choices: Choice[];
};
/** How bytes are written; it needs the language. */
export type Size = (bytes: number) => string;

const DAY = 86_400_000;
const share = ({ progress }: UpdateStatus) => (progress?.total ? progress.done / progress.total : 0);
/** With reduced motion the line moves in steps of 10 %. */
export const steps = (value: number, isReduced: boolean) => (isReduced ? Math.floor(value * 10 + 1e-9) / 10 : value);

const FAILURES: Record<string, [foot: string, sign: IconName]> = {
  offline: ["offline", "offline"],
  verification: ["verification", "unverified"],
  diskSpace: ["diskSpace", "disk"],
};

export function footOf(status: UpdateStatus): Foot | undefined {
  const { state, error, security, offer } = status;
  const line = (name: string, sign: Sign, isAsking = false): Foot => ({ key: `updates.foot.${name}`, sign, isAsking });
  if (state === "preparing") return line("preparing", "spin");
  if (state === "downloading" && !status.quiet) return { ...line("downloading", "download"), progress: share(status) };
  if (security) return line("needed", "shield", true);
  if (state === "available" && offer && !status.hidden) return line("available", "dot", true);
  if (state === "ready") return line("ready", "dot", true);
  if (state === "scheduled") return line("scheduled", "check");
  if (state === "manual") return line("manual", "warning");
  if (state === "failed") return line(...(FAILURES[error?.code ?? ""] ?? ["failed", "warning"]));
}

const close: Choice = { text: "updates.do.close", act: "close" };
const PAGE: Choice = { text: "updates.do.page", act: "page" };

function failure(status: UpdateStatus, size: Size): Notice {
  const { error, offer, current, options } = status;
  const code = error?.code ?? "internal";
  const kept: Words = ["updates.text.kept", current.version];
  const again = (text: string, isPrimary = false): Choice[] => [close, { text: `updates.do.${text}`, act: "download", isPrimary }];
  if (code === "offline") return { title: ["updates.head.offline"], text: [`updates.text.offline.${options.dailyCheck ? "daily" : "hand"}`], choices: again("tryNow") };
  if (code === "clock") return { title: ["updates.head.clock"], text: kept, choices: again("tryAgain") };
  if (code === "server" || code === "download") return { title: [offer ? "updates.head.download" : "updates.head.check"], text: kept, choices: again("retry", true) };
  if (code === "verification") return { title: ["updates.head.verification"], text: ["updates.text.verification"], link: "means", choices: again("downloadAgain") };
  if (code === "diskSpace") {
    const text: Words = error?.neededBytes != null && error.freeBytes != null ? ["updates.text.diskSpace", size(error.neededBytes), size(error.freeBytes)] : kept;
    return { title: ["updates.head.diskSpace"], text, choices: again("tryAgain") };
  }
  return { title: [code === "blocked" ? "updates.head.blocked" : "updates.head.installer"], text: ["updates.text.lost"], choices: [close, PAGE] };
}

/** "Update now" of a security update: what it does in this state. Nothing while something is on its way. */
export function urgentAct({ state, offer }: UpdateStatus): Act | undefined {
  if (state === "manual") return "page";
  if (offer && ["available", "failed", "ready", "scheduled"].includes(state)) return "restart";
  if (state === "idle" || state === "failed") return "check";
}

const whyOf = ({ state, waitReason }: UpdateStatus): Words | undefined => (state === "available" && waitReason === "metered" ? ["updates.text.metered"] : undefined);

/** `about`: the size and channel of the offer in one line. */
export function noticeOf(status: UpdateStatus, about: string, size: Size): Notice | undefined {
  const { state, offer, error, security, manualReason } = status;
  const version = offer?.version ?? security?.minimum ?? "";
  const setback: Words | undefined = !error ? undefined : error.code === "offline" ? [`updates.text.offline.${status.options.dailyCheck ? "daily" : "hand"}`] : ["updates.text.busy"];
  if (state === "preparing") return { title: ["updates.head.preparing"], isSaved: true, choices: [close] };
  if (state === "downloading") return { title: ["updates.head.downloading", version], text: ["updates.size.of", String(Math.floor((status.progress?.done ?? 0) / 1048576)), size(status.progress?.total ?? offer?.bytes ?? 0)], progress: share(status), choices: [close] };
  if (state === "failed") return failure(status, size);
  if (state === "manual") return { title: ["updates.head.manual"], text: [`updates.text.${manualReason ?? "notWritable"}`], choices: [close, PAGE] };
  if (security) {
    const act = urgentAct(status);
    const choices: Choice[] = act ? [{ text: act === "check" ? "updates.do.check" : "updates.do.now", act, isPrimary: true }] : [close];
    return { title: ["updates.head.needed", version], text: offer ? ["updates.text.needed", size(offer.bytes)] : undefined, isSaved: !offer, link: "fixed", setback, choices };
  }
  if (state === "available") return { title: ["updates.head.available", version], text: [about], hasNotes: true, why: whyOf(status), link: "all", choices: [{ text: "updates.do.later", act: "later" }, { text: "updates.do.download", act: "download", isPrimary: true }] };
  if (state === "ready") return { title: ["updates.head.ready", version], text: [about], hasNotes: true, link: "all", isSaved: true, setback, choices: [{ text: "updates.do.later", act: "later" }, { text: "updates.do.restart", act: "restart", isPrimary: true }] };
  if (state === "scheduled") return { title: ["updates.head.ready", version], text: ["updates.text.scheduled"], isSaved: true, setback, choices: [close, { text: "updates.do.restartNow", act: "restart", isPrimary: true }] };
}

/** The line of the settings. `moment`: when something was, in words. */
export type Line = { sign?: Sign; text: Words; why?: Words; choice: Choice; isWaiting?: boolean };
export function lineOf(status: UpdateStatus, now: number, size: Size, moment: (at: number, isDayOnly?: boolean) => string): Line {
  const { state, offer, lastCheckedAt: checked, newestManifestAt: newest } = status;
  const check: Choice = { text: "updates.do.check", act: "check" };
  if (state === "checking") return { sign: "spin", text: ["updates.line.checking"], choice: check, isWaiting: true };
  if (state === "disabled") return { text: ["updates.line.disabled"], choice: check, isWaiting: true };
  if (state === "preparing") return { sign: "spin", text: ["updates.head.preparing"], choice: check, isWaiting: true };
  const urgent: Choice | undefined = status.security && urgentAct(status) === "restart" ? { text: "updates.do.now", act: "restart", isPrimary: true } : undefined;
  if (state === "available" && offer) return { sign: "dot", text: ["updates.line.available", offer.version, size(offer.bytes)], why: whyOf(status), choice: urgent ?? { text: "updates.do.download", act: "download", isPrimary: true } };
  if (state !== "idle") {
    const notice = noticeOf(status, "", size)!;
    if (state === "downloading") return { sign: "download", text: ["updates.line.downloading", ...notice.text!.slice(1)], choice: check, isWaiting: true };
    const isBad = state === "failed" || state === "manual";
    return { sign: isBad ? "warning" : state === "ready" ? "dot" : "check", text: state === "scheduled" ? notice.text! : notice.title, choice: urgent ?? notice.choices.at(-1)! };
  }
  if (!checked) return { text: ["updates.line.never"], choice: check };
  if (now - checked > 30 * DAY) return { text: ["updates.line.noNews", moment(newest ?? checked, true)], choice: check };
  if (!status.checkedByHand) return { text: ["updates.line.last", moment(checked)], choice: check };
  return { sign: "fine", text: now - checked < 120_000 ? ["updates.line.current"] : ["updates.line.current.at", moment(checked)], choice: check };
}

/** What is said once when the state changes. `isAsked`: the student started it. */
export function spokenOf(before: UpdateStatus | undefined, status: UpdateStatus, isAsked: boolean): Words[] {
  const { state, error, offer } = status;
  const version = offer?.version ?? "";
  if (status.security && !before?.security) return [["updates.banner"]];
  if (before?.state === state && before.error?.code === error?.code) return [];
  if (error && (state === "ready" || state === "scheduled")) return [noticeOf(status, "", String)?.setback ?? ["updates.text.busy"]];
  if (before?.state === "preparing") return state === "failed" ? [["updates.foot.failed"], failure(status, String).title] : [];
  const foot = footOf(status);
  if (!foot || status.security) return [];
  if (state === "available" || state === "ready") return [[foot.key], [`Tabula ${version}`]];
  if (state === "scheduled") return [["updates.text.scheduled"]];
  if (state === "downloading" && isAsked) return [["updates.head.downloading", version]];
  if (state === "failed" && (error?.code !== "offline" || isAsked)) return [[foot.key], failure(status, String).title];
  return [];
}

/** The two switches: installing by itself needs the daily look, and says so. */
export function switchesOf({ options, automaticAvailable }: UpdateStatus) {
  return {
    daily: { isOn: options.dailyCheck, text: `updates.daily.${options.dailyCheck ? "on" : "off"}` },
    automatic: { isOn: automaticAvailable && options.automatic, isBlocked: !automaticAvailable, text: `updates.automatic.${!automaticAvailable ? "blocked" : options.automatic ? "on" : "off"}` },
  };
}
