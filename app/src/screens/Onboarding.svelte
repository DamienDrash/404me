<script lang="ts">
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import ProfileForm from "../components/ProfileForm.svelte";
  import MailForm from "../components/MailForm.svelte";
  import LocaleSwitcher from "../components/LocaleSwitcher.svelte";
  import { t } from "../lib/i18n.svelte";

  type Step = "intro" | "profile" | "mail";
  // svelte-ignore state_referenced_locally
  let step = $state<Step>(app.status?.initialized ? "profile" : "intro");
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
  <div class="head">
    <picture>
      <source srcset="/logo-black.png" media="(prefers-color-scheme: light)" />
      <img src="/logo-white.png" alt="404ME" width="72" height="72" />
    </picture>
    <ol class="steps" aria-label={t("onboarding.stepsLabel")}>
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
</main>

<style>
  .onboarding {
    max-width: 760px;
    margin: 0 auto;
    padding: 40px 28px 80px;
    overflow-y: auto;
    height: 100vh;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 32px;
  }
  .head img {
    width: 72px;
    height: 72px;
    display: block;
  }
  .steps {
    display: flex;
    gap: 18px;
    list-style: none;
    padding: 0;
    margin: 0;
    font-size: 0.9rem;
    color: var(--muted);
  }
  .steps li.current {
    color: var(--text);
  }
  .steps li.current .mono {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .steps .mono {
    display: inline-block;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    width: 22px;
    height: 22px;
    text-align: center;
    line-height: 20px;
    margin-right: 4px;
  }
  h1 {
    font-size: 2rem;
  }
  .lead {
    font-size: 1.05rem;
    margin-bottom: 24px;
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
</style>
