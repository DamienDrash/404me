// Names of the free leak services (proper names, the same in every language).
import type { MailService } from "../../lib/types";

export const SERVICE_NAMES: Record<MailService, string> = {
  hpi: "HPI Identity Leak Checker",
  uni_bonn: "Leak Checker Uni Bonn",
  hibp_notify: "Have I Been Pwned",
};

/** How long after opening a service's page 404ME waits for its result mail. */
export const WAIT_MS = 30 * 60 * 1000;
/** Interval and number of automatic pickups while waiting. */
export const POLL_MS = 120 * 1000;
export const MAX_POLLS = 15;
