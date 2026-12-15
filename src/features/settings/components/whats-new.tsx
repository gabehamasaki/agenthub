import changelog from "../../../../CHANGELOG.md?raw";
import { Markdown } from "../../../components/markdown";
import { parseChangelog } from "../utils/parse-changelog";

const RELEASES = parseChangelog(changelog);

function formatDate(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/** What changed in each version. `currentVersion` is marked so it is clear where the user stands. */
export function WhatsNew({ currentVersion }: { currentVersion: string | undefined }) {
  return (
    <div className="whats-new">
      {RELEASES.map(({ version, date, body }) => (
        <section key={version} className="window">
          <h2 className="window-title">
            Versão {version} <small>{formatDate(date)}</small>
            {version === currentVersion && <span className="current-version">Você está aqui</span>}
          </h2>
          <Markdown text={body} onOpenDocument={() => undefined} />
        </section>
      ))}
    </div>
  );
}
