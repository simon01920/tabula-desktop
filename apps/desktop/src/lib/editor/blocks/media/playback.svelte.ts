// What the sound and the video player share: the state of a media element and the keys of a selected one.
import { timeText } from "./logic.ts";

export class Playback {
  element?: HTMLMediaElement;
  isPaused = $state(true);
  isMuted = $state(false);
  time = $state(0);
  length = $state(0);
  rate = $state(1);
  get clock() {
    return `${timeText(this.time)} / ${timeText(this.length)}`;
  }
  toggle = () => {
    const { element } = this;
    if (element) void (element.paused ? element.play() : Promise.resolve(element.pause())).catch(() => {});
  };
  seek(to: number) {
    if (this.element) this.element.currentTime = this.time = Math.min(this.length, Math.max(0, to));
  }
  /** Space plays, the arrows go 5 seconds (SHORTCUTS §4). True: taken. */
  press(key: string): boolean {
    if (key === " ") this.toggle();
    else if (key === "ArrowLeft") this.seek(this.time - 5);
    else if (key === "ArrowRight") this.seek(this.time + 5);
    else return false;
    return true;
  }
  /** Loads only the head of the file, and only once it is near the part of the note that is seen. Never starts by itself. */
  attach = (src: string) => (element: HTMLMediaElement) => {
    this.element = element;
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      element.src = src;
      observer.disconnect();
    }, { root: element.closest(".scroll"), rootMargin: "400px" });
    observer.observe(element.parentElement!); // an audio element without controls has no box of its own
    return () => {
      observer.disconnect();
      element.pause();
    };
  };
}
