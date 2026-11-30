<script lang="ts">
  import { api } from "../lib/api";
  import { attempt } from "../lib/app.svelte";

  const DOCS = "https://github.com/DamienDrash/404me/blob/main/docs/recht/Rechtsrahmen.md";
  const REPO = "https://github.com/DamienDrash/404me";

  const rules: { title: string; text: string }[] = [
    {
      title: "Alles bleibt bei dir",
      text: "404ME läuft nur auf deinem Gerät. Du verschickst die Anträge aus deinem eigenen Postfach oder selbst. Es gibt keinen Server, der deine Daten sieht.",
    },
    {
      title: "E-Mail und Brief zuerst",
      text: "Ein Antrag nach der DSGVO braucht keine bestimmte Form. 404ME nutzt die veröffentlichte Datenschutz-Adresse des Brokers. Formulare sind nur ein Ausweg, wenn es keine Adresse gibt.",
    },
    {
      title: "Kein CAPTCHA-Knacken",
      text: "404ME löst keine CAPTCHAs und umgeht keine Sperren. Muss ein Formular sein, füllst du es selbst aus und schickst es selbst ab.",
    },
    {
      title: "Ein Brief, alle Rechte",
      text: "Der Antrag bündelt Widerspruch gegen Werbung (Art. 21), Löschung (Art. 17) und die Bitte, Empfänger zu informieren (Art. 19). Auf Wunsch kommt Auskunft (Art. 15) dazu. Ein knapper Sperrvermerk darf bleiben, damit du nicht erneut erfasst wirst.",
    },
    {
      title: "Vertretung nur mit Vollmacht",
      text: "Für Angehörige kannst du mit schriftlicher Vollmacht handeln – je Broker eine. Unentgeltlich im Familienkreis ist das erlaubt; für Fremde oder gegen Geld gelten die Grenzen des Rechtsdienstleistungsgesetzes.",
    },
    {
      title: "Keine Ausweiskopien",
      text: "404ME sammelt und verschickt keine Ausweise. Deine Identität ergibt sich aus Name, Anschrift und E-Mail. Besteht ein Broker auf einem Ausweis, entscheidest du selbst – geschwärzt und direkt.",
    },
    {
      title: "Suchen nur nach dir",
      text: "Die optionale Suche prüft nur, ob du selbst wieder auftauchst. Sie beachtet robots.txt, fragt langsam an und speichert nur Adresse, Zeitpunkt und eine Prüfsumme – keine fremden Daten.",
    },
    {
      title: "Fristen im Griff",
      text: "Ein Broker hat einen Monat Zeit, mit Verlängerung höchstens drei. Danach bereitet 404ME eine Erinnerung vor, später eine Beschwerde bei der Aufsichtsbehörde deines Bundeslandes. Schweigt die Behörde drei Monate, weist 404ME auf Art. 78 Abs. 2 DSGVO hin.",
    },
    {
      title: "Kein Missbrauch",
      text: "Je Person und Broker gibt es nur einen offenen Antrag. Neu beantragen darfst du erst, wenn deine Daten nach Erledigung wieder auftauchen. 404ME fordert keinen Schadensersatz und macht keine Vergleichsangebote.",
    },
    {
      title: "Nachweise sichern",
      text: "Versandte Mails, Antworten und Screenshots werden lokal gesichert. Für eine Beschwerde oder eine Beratung exportierst du alles als Akte (ZIP).",
    },
    {
      title: "Bei Ablehnung: Beratung statt Automatik",
      text: "Lehnt ein Broker mit einer Begründung ab, prüft 404ME das nicht rechtlich und argumentiert nicht automatisch dagegen. Das ist Einzelfallberatung – dafür sind Verbraucherzentralen und Anwältinnen und Anwälte da.",
    },
  ];
</script>

<h1 tabindex="-1">Rechtliches &amp; Hilfe</h1>

<div class="notice warn">
  <p>
    <strong>Keine Rechtsberatung.</strong> 404ME ist ein Open-Source-Werkzeug, das Musterschreiben erstellt und Fristen
    verfolgt. Es prüft deinen Einzelfall nicht. Im Zweifel wende dich an eine Verbraucherzentrale oder eine Anwältin bzw.
    einen Anwalt.
  </p>
</div>

<h2>Die Regeln, nach denen 404ME arbeitet</h2>
<p class="muted">Sie folgen aus der rechtlichen Analyse des Projekts und sind im Programm fest eingebaut.</p>
<ol class="rules">
  {#each rules as r (r.title)}
    <li>
      <h3>{r.title}</h3>
      <p>{r.text}</p>
    </li>
  {/each}
</ol>

<h2>So läuft ein Vorgang</h2>
<p class="mono small flow">
  Entwurf → Versendet → (Rückfrage) → Erledigt<br />
  Versendet → Überfällig → Erinnert → Beschwerde → Erledigt<br />
  Abgelehnt → Beschwerde oder Übergabe an Beratung<br />
  Erledigt → Wiedergefunden → neuer Antrag
</p>

<h2>Mehr lesen</h2>
<div class="actions">
  <button onclick={() => attempt(() => api.openExternal(DOCS))}>Rechtsrahmen (ausführlich)</button>
  <button onclick={() => attempt(() => api.openExternal(REPO))}>Projekt auf GitHub</button>
</div>
<p class="small muted spaced">
  404ME ist freie Software (MIT oder Apache-2.0). Der Broker-Katalog steht unter CC0. Mitmachen, Fehler melden und
  Broker ergänzen: über das Projekt auf GitHub.
</p>

<style>
  .rules {
    padding-left: 22px;
    max-width: 780px;
  }
  .rules li {
    margin-bottom: 14px;
  }
  .rules h3 {
    margin-bottom: 2px;
  }
  .rules li::marker {
    font-family: var(--mono);
    color: var(--accent);
  }
  .flow {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 12px 16px;
    max-width: 780px;
  }
  .spaced {
    margin-top: 14px;
  }
</style>
