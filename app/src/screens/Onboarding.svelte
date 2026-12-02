<script lang="ts">
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import ProfileForm from "../components/ProfileForm.svelte";
  import MailForm from "../components/MailForm.svelte";
  import LocaleSwitcher from "../components/LocaleSwitcher.svelte";
  import { t } from "../lib/i18n.svelte";
  import { tick } from "svelte";

  type Step = "intro" | "profile" | "mail";
  // svelte-ignore state_referenced_locally
  let step = $state<Step>(app.status?.initialized ? "profile" : "intro");

  // When the step changes, move focus to its heading so screen readers
  // announce the new step (B6); not on the first render.
  let firstStep = true;
  $effect(() => {
    void step;
    if (firstStep) {
      firstStep = false;
      return;
    }
    tick().then(() => document.querySelector<HTMLElement>("main h1")?.focus());
  });
  let creating = $state(false);
  let accepted = $state(false);

  async function setup() {
    creating = true;
    const ok = await attempt(async () => {
      await api.initApp();
      await app.refreshStatus();
      return true;
    });
    creating = false;
    if (ok) step = "profile";
  }

  async function finish() {
    app.onboardingDone = true;
    await attempt(() => app.refreshStatus());
    app.go({ name: "catalog" });
  }

  const PROMISES = ["local", "sender", "noId", "noTricks", "noAdvice", "noTelemetry"] as const;

  const steps: { id: Step; label: string }[] = [
    { id: "intro", label: "onboarding.steps.intro" },
    { id: "profile", label: "onboarding.steps.profile" },
    { id: "mail", label: "onboarding.steps.mail" },
  ];
</script>

<main class="onboarding">
  <div class="sheet smoke on-glass">
  <div class="head">
    <img src="/logo-white.png" alt="404ME" width="56" height="56" />
    <!-- Step indicator as a glass bar with a spotlight on the current step (R3). -->
    <ol class="steps" aria-label={t("onboarding.stepsLabel")} style:--active={steps.findIndex((s) => s.id === step)}>
      {#each steps as s, i (s.id)}
        <li class:current={s.id === step} aria-current={s.id === step ? "step" : undefined}>
          <span class="mono">{i + 1}</span> {t(s.label)}
        </li>
      {/each}
    </ol>
  </div>

  {#if step === "intro"}
    <h1 tabindex="-1" class="cursor">Person not found</h1>
    <LocaleSwitcher id="ob-locale" />
    <p class="lead">{t("onboarding.intro.lead")}</p>

    <div class="card">
      <h2>{t("onboarding.intro.promiseTitle")}</h2>
      <ul class="promise">
        {#each PROMISES as k (k)}
          <li><strong>{t(`onboarding.promise.${k}.title`)}</strong> {t(`onboarding.promise.${k}.text`)}</li>
        {/each}
      </ul>
    </div>

    <label class="check">
      <input type="checkbox" bind:checked={accepted} />
      <span>{t("onboarding.intro.accept")}</span>
    </label>
    <div class="actions spaced">
      <button class="primary" onclick={setup} disabled={!accepted || creating}>
        {creating ? t("onboarding.intro.settingUp") : t("onboarding.intro.setup")}
      </button>
      <span class="small muted">{t("onboarding.intro.setupHint")}</span>
    </div>
  {:else if step === "profile"}
    <h1 tabindex="-1">{t("onboarding.profile.title")}</h1>
    <p class="lead">{t("onboarding.profile.lead")}</p>
    <div class="card">
      <ProfileForm submitLabel={t("onboarding.profile.submit")} onsaved={() => (step = "mail")} />
    </div>
  {:else}
    <h1 tabindex="-1">{t("onboarding.mail.title")}</h1>
    <p class="lead">{t("onboarding.mail.lead")}</p>
    <div class="card">
      <h2>{t("onboarding.mail.withAccount")}</h2>
      <MailForm settings={null} submitLabel={t("onboarding.mail.submit")} onsaved={finish} />
    </div>
    <div class="card">
      <h2>{t("onboarding.mail.withoutAccount")}</h2>
      <p>{t("onboarding.mail.withoutText")}</p>
      <button onclick={finish}>{t("onboarding.mail.continueWithout")}</button>
    </div>
  {/if}
  </div>
</main>

<style>
  /* Glass card over the space backdrop (docs/DESIGN-LANGUAGE.md §10). */
  .onboarding {
    height: 100vh;
    overflow-y: auto;
    padding: 48px 24px 80px;
    background:
      radial-gradient(900px 520px at 20% -10%, rgba(50, 90, 149, 0.55), transparent 70%),
      radial-gradient(700px 480px at 110% 110%, rgba(38, 75, 61, 0.45), transparent 70%),
      var(--space);
  }
  .sheet {
    max-width: 760px;
    margin: 0 auto;
    padding: 28px 32px 32px;
    border-radius: var(--r-glass);
    animation: sheet-in var(--t-slow) var(--ease-out) both;
  }
  @keyframes sheet-in {
    from {
      opacity: 0;
      transform: translateY(10px);
      filter: blur(6px);
    }
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 28px;
    flex-wrap: wrap;
  }
  .head img {
    width: 56px;
    height: 56px;
    display: block;
  }
  .steps {
    --w: calc(100% / 3);
    position: relative;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    list-style: none;
    padding: 4px;
    margin: 0;
    font-size: 13px;
    color: var(--glass-muted);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid var(--glass-rim);
    min-width: 420px;
  }
  /* Spotlight: light cone (::before) and mint strip (::after) slide together. */
  .steps::before,
  .steps::after {
    content: "";
    position: absolute;
    pointer-events: none;
    transition: left var(--t-slow) var(--ease-out);
  }
  .steps::before {
    top: 0;
    bottom: 0;
    left: calc(4px + var(--active) * (100% - 8px) / 3);
    width: calc((100% - 8px) / 3);
    background: linear-gradient(180deg, rgba(156, 252, 222, 0.3), transparent 75%);
  }
  .steps::after {
    top: -1px;
    height: 3px;
    width: calc((100% - 8px) / 3 * 0.56);
    left: calc(4px + var(--active) * (100% - 8px) / 3 + (100% - 8px) / 3 * 0.22);
    border-radius: 0 0 3px 3px;
    background: var(--glow);
    box-shadow: 0 0 12px var(--glow);
  }
  .steps li {
    position: relative;
    padding: 8px 12px;
    text-align: center;
    white-space: nowrap;
  }
  .steps li.current {
    color: var(--glass-text);
    font-weight: 600;
  }
  .steps .mono {
    display: inline-block;
    width: 20px;
    height: 20px;
    line-height: 18px;
    border-radius: 999px;
    border: 1px solid var(--glass-rim);
    text-align: center;
    margin-right: 4px;
    font-size: 11px;
  }
  .steps li.current .mono {
    background: var(--glow);
    border-color: var(--glow);
    color: var(--pill-ink);
  }
  h1 {
    font-size: 34px;
  }
  .lead {
    font-size: 15px;
    color: var(--glass-text);
    margin-bottom: 24px;
  }
  .card {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid var(--glass-rim);
  }
  .promise {
    margin: 0;
    padding-left: 20px;
  }
  .promise li {
    margin-bottom: 8px;
  }
  .spaced {
    margin-top: 18px;
  }
  @media (max-width: 640px) {
    .steps {
      min-width: 0;
      width: 100%;
    }
  }
</style>
