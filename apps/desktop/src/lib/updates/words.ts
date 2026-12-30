// The formats that the texts about updates need.
import type { UpdateOffer } from "../bindings/UpdateOffer";
import { region, t } from "../i18n/index.svelte";
import { formatMoment } from "../views/format";

export const size = (bytes: number) => new Intl.NumberFormat(region(), { style: "unit", unit: "megabyte", unitDisplay: "short", maximumFractionDigits: 0 }).format(Math.round(bytes / 1048576));
/** "14 MB, Stable" */
export const about = (offer: UpdateOffer | null) => (offer ? `${size(offer.bytes)}, ${t(`updates.channel.${offer.channel}`)}` : "");
export function moment(at: number, isDayOnly = false) {
  const [day, time] = formatMoment(region(), at, Date.now());
  return isDayOnly ? day : t("updates.moment", day, time);
}
