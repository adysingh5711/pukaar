import type { Metadata } from "next";
import Link from "next/link";
import { JsonLd } from "@/components/JsonLd";
import { LegalPage } from "@/components/LegalPage";
import { links, maker, routes, site } from "@/lib/content";
import { aboutGraph, pageMeta } from "@/lib/seo";
import { status, statusLabels } from "@/lib/status";

const title = "About Pukaar";
// The <title> tag is longer than the visible heading so it carries what the page covers.
const metaTitle = "About Pukaar: who made it, how it works and what runs today";
const description =
  "Pukaar is a community app and tool for any shared place. A fix counts only when residents confirm it. See who made it, how it is built and what works today.";

export const metadata: Metadata = pageMeta({ title: metaTitle, description, path: routes.about, ownImage: true });

export default function AboutPage() {
  return (
    <>
      <JsonLd data={aboutGraph(title, description)} />
      <LegalPage
        title={title}
        crumb="About"
        byline={
          <>
            Made by <a href={maker.github} rel="me" className="underline underline-offset-4 hover:text-signal">{maker.name}</a>
          </>
        }
      >
        <h2>What Pukaar is</h2>
        <p>A community app for any shared place, and a community tool for the people in it: reports, chat, meetings and a showcase of what members built. It is built on the Logos web3 stack, and it works the same for every kind of place: a pop-up city, a residency, a camp, a co-op, a building or a neighborhood.</p>
        <p>
          The place can be a camp, a building or a neighborhood. Each member&apos;s app keeps a full copy of the site&apos;s record once synced. No company server holds the only copy.
        </p>

        <h2>The rule that makes it different</h2>
        <p>
          A steward can claim a fix. The claim counts only after the reporter, or two other residents, confirm it. The person who made the claim never confirms it. If the fault comes back, the reporter can reopen the report.
        </p>
        <p>
          Nothing is deleted. Each member signs their own events into a log that only grows. A rewrite of that log shows as a fork. Pukaar records who said a fix happened. It cannot see whether the repair happened.
        </p>

        <h2>Who made it and how it is built</h2>
        <p>
          Pukaar is an independent app. It is not affiliated with other products named Pukaar, such as Pukaar Community, Pukaar.ai or Pukaar Eco.
        </p>
        <p>
          It is built on <a href={links.basecamp}>Logos Basecamp</a> for the Field Station brief. {maker.name} made it and signs the releases. The name is public in the trusted-signer entry in <a href={links.signerEntry}>the package source file</a>. The GitHub user is <a href={maker.github} rel="me">{maker.handle}</a>.
        </p>
        <ul>
          <li>
            Open source at the <a href={links.repo}>GitHub repository</a>, dual-licensed MIT or Apache-2.0.
          </li>
          <li>
            Version {site.version.replace(/^v/, "")} is a pilot. No security audit has been done yet.
          </li>
          <li>Members sync over Logos Delivery, the Logos peer-to-peer network.</li>
          <li>Releases are signed with lgx. Basecamp does not enforce those signatures yet.</li>
        </ul>

        <h2>What ran so far</h2>
        <p>
          The Dhun residency ran with residents only. No staff took part. No figures are shared.
        </p>

        <h2>The honest limits</h2>
        <ul>
          <li>Pukaar runs on a Mac with Apple silicon and on 64-bit Linux laptops. Intel Macs and Windows are not supported.</li>
          <li>A phone path is planned. It has no date.</li>
          <li>Pukaar needs an internet link. Sites with no internet are not supported yet.</li>
          <li>The key file on your disk is not encrypted.</li>
        </ul>
        <p>What works today, in the words of the release notes:</p>
        <ul>
          {status.map((s) => (
            <li key={s.item}>
              <strong>{s.item}</strong> ({statusLabels[s.state]}). {s.note}
            </li>
          ))}
        </ul>

        <h2>Where to read more</h2>
        <ul>
          <li><Link href={routes.install}>Install</Link>: steps for a Mac or a Linux laptop</li>
          <li><a href={links.repo}>Pukaar on GitHub</a></li>
          <li><a href={links.release}>Release {site.version}</a></li>
          <li><a href={links.docs}>Documentation on GitHub</a></li>
          <li><a href={links.wiki}>Pukaar on the Parallel Wiki</a>, the project page written by the maker</li>
          <li><Link href={routes.security}>Security</Link></li>
          <li><Link href={routes.contact}>Contact</Link></li>
          <li><a href={links.logos}>Logos</a></li>
          <li><a href={links.basecamp}>Logos Basecamp</a> on GitHub</li>
        </ul>
      </LegalPage>
    </>
  );
}
