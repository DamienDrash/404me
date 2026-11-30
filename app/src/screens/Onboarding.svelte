<script lang="ts">
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import ProfileForm from "../components/ProfileForm.svelte";
  import MailForm from "../components/MailForm.svelte";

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

  const steps: { id: Step; label: string }[] = [
    { id: "intro", label: "Einrichten" },
    { id: "profile", label: "Profil" },
    { id: "mail", label: "Versand" },
  ];
</script>

<main class="onboarding">
  <div class="head">
    <picture>
      <source srcset="/logo-black.png" media="(prefers-color-scheme: light)" />
      <img src="/logo-white.png" alt="404ME" width="72" height="72" />
    </picture>
    <ol class="steps" aria-label="Schritte">
      {#each steps as s, i (s.id)}
        <li class:current={s.id === step} aria-current={s.id === step ? "step" : undefined}>
          <span class="mono">{i + 1}</span> {s.label}
        </li>
      {/each}
    </ol>
  </div>

  {#if step === "intro"}
    <h1 tabindex="-1" class="cursor">Person not found</h1>
    <p class="lead">
      404ME hilft dir, Datenbroker aufzufordern, deine Daten nicht mehr für Werbung zu nutzen und zu löschen – mit
      Widerspruch und Löschantrag nach der DSGVO. Die App behält die Fristen im Blick, erinnert nach, und bereitet am
      Ende eine Beschwerde bei der Datenschutz-Aufsichtsbehörde vor.
    </p>

    <div class="card">
      <h2>Dein Versprechen von 404ME</h2>
      <ul class="promise">
        <li><strong>Alles bleibt auf diesem Gerät.</strong> Profil, Schreiben, Antworten und Nachweise liegen in einer verschlüsselten Datenbank. Der Schlüssel liegt im Schlüsselbund deines Betriebssystems.</li>
        <li><strong>Du bist Absender.</strong> Anträge gehen aus deinem eigenen Postfach raus – oder du versendest Entwürfe selbst. Es gibt keinen 404ME-Server.</li>
        <li><strong>Keine Ausweiskopien.</strong> 404ME speichert und verschickt keine Ausweisdokumente.</li>
        <li><strong>Keine Tricks.</strong> Kein automatisches Lösen von CAPTCHAs, keine Formular-Bots. Formulare füllst du selbst aus.</li>
        <li><strong>Keine Rechtsberatung.</strong> 404ME bewertet Ablehnungen nicht rechtlich und fordert keinen Schadensersatz. Bei Streit hilft die Verbraucherzentrale oder eine Anwältin/ein Anwalt.</li>
        <li><strong>Keine Telemetrie.</strong> Die App sendet nichts über dich an Dritte.</li>
      </ul>
    </div>

    <label class="check">
      <input type="checkbox" bind:checked={accepted} />
      <span>Ich habe verstanden: 404ME ist ein Werkzeug, keine Rechtsberatung. Ich versende die Anträge selbst und in meinem eigenen Namen (oder mit Vollmacht).</span>
    </label>
    <div class="actions spaced">
      <button class="primary" onclick={setup} disabled={!accepted || creating}>
        {creating ? "Richtet ein …" : "Einrichten"}
      </button>
      <span class="small muted">Legt die verschlüsselte Datenbank an. Dein Betriebssystem fragt evtl. nach dem Zugriff auf den Schlüsselbund.</span>
    </div>
  {:else if step === "profile"}
    <h1 tabindex="-1">Für wen sollen Daten gelöscht werden?</h1>
    <p class="lead">
      Lege das erste Profil an. Diese Angaben kommen in die Schreiben, damit der Broker dich finden kann – mehr braucht
      er nicht. Weitere Profile (z. B. Familienmitglieder) kannst du später hinzufügen.
    </p>
    <div class="card">
      <ProfileForm submitLabel="Profil anlegen & weiter" onsaved={() => (step = "mail")} />
    </div>
  {:else}
    <h1 tabindex="-1">Wie sollen Anträge verschickt werden?</h1>
    <p class="lead">
      Am bequemsten versendet 404ME direkt über dein Mailkonto (SMTP). Das Passwort liegt dann im Schlüsselbund des
      Betriebssystems. Du kannst auch ohne Mailkonto arbeiten und jeden Entwurf selbst aus deinem Mailprogramm senden.
    </p>
    <div class="card">
      <h2>Mit Mailkonto</h2>
      <MailForm settings={null} submitLabel="Speichern & los geht's" onsaved={finish} />
    </div>
    <div class="card">
      <h2>Ohne Mailkonto – Entwürfe selbst versenden</h2>
      <p>
        404ME speichert jeden Antrag als <code>.eml</code>-Datei, die du in deinem Mailprogramm öffnest und abschickst.
        Danach markierst du ihn als versendet – ab dann läuft die Frist.
      </p>
      <button onclick={finish}>Ohne Mailkonto weiter</button>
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
