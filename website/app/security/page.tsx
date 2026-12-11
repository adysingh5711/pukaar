import type { Metadata } from "next";
import Link from "next/link";
import { LegalPage } from "@/components/LegalPage";
import { links, routes } from "@/lib/content";
import { pageMeta } from "@/lib/seo";

export const metadata: Metadata = pageMeta({
  title: "Security and responsible disclosure",
  description:
    "How to report a security problem in Pukaar. Report it privately on GitHub, test only your own setup and learn what to expect from the maintainers.",
  path: routes.security,
  ownImage: true,
});

const advisory = "https://github.com/adysingh5711/pukaar/security/advisories/new";

export default function SecurityPage() {
  return (
    <LegalPage title="Security and responsible disclosure">
      <p>
        Pukaar is an unaudited pilot. We want to hear about security problems and fix them. This page explains how to report one.
      </p>

      <h2>What Pukaar protects</h2>
      <p>
        Pukaar proves who said what and that history was not quietly rewritten. It does not prove that a fault was physically fixed. Events are signed but not encrypted. The <a href={links.security}>security document</a> lists the threats, who can see what and what still leaks. Read it before you report. A known limit in that document is not a new vulnerability.
      </p>

      <h2>What to report</h2>
      <ul>
        <li>A way to forge, change or hide a signed event</li>
        <li>A way to act as another member or to skip the role rules</li>
        <li>A way to read data that the app encrypts</li>
        <li>Malformed input that crashes the app or corrupts a board</li>
        <li>A flaw in the release packages or in how they are signed</li>
        <li>A flaw in the on-chain program</li>
        <li>A flaw in this website</li>
      </ul>
      <p>
        Report flaws in Logos Basecamp, Delivery, Storage or LEZ to the Logos project. Tell us as well if the flaw affects Pukaar.
      </p>

      <h2>How to report privately</h2>
      <p>
        Open a private report with <a href={advisory}>GitHub private vulnerability reporting</a>. Do not open a public issue for a vulnerability. Public issues are for everything else.
      </p>
      <p>A good report includes:</p>
      <ul>
        <li>what you found and why it matters</li>
        <li>the Pukaar version and your operating system</li>
        <li>steps that reproduce it</li>
        <li>any logs or files that help, with no real member data in them</li>
      </ul>

      <h2>What not to do</h2>
      <ul>
        <li>Do not test against sites, devices or data that belong to other people. Test only on a site that you created, with your own devices.</li>
        <li>Do not read, change or share data that belongs to someone else.</li>
        <li>Do not flood the shared Logos networks or try to take them down.</li>
        <li>Do not use social engineering against members or maintainers.</li>
        <li>Do not make the problem public before we have had a chance to fix it.</li>
      </ul>

      <h2>What to expect</h2>
      <ul>
        <li>We read every report and answer in the private thread.</li>
        <li>We do not promise a response time.</li>
        <li>We tell you whether we accept the report as a vulnerability.</li>
        <li>We agree a date with you before we publish the details.</li>
        <li>We credit you in the fix if you want that.</li>
        <li>There is no bug bounty yet.</li>
      </ul>

      <h2>Check what you install</h2>
      <p>
        We sign the release packages with <code>lgx</code>. Basecamp does not enforce signatures yet, so you can check them yourself. The <a href={links.security}>security document</a> has the steps and the publisher key.
      </p>

      <h2>Protect your own key</h2>
      <p>
        The key file on your disk is not encrypted. Anyone who copies it can sign as you. Keep your computer secure and export an identity backup with a strong password. See the <Link href={routes.privacy}>privacy policy</Link> for what the app shares.
      </p>
    </LegalPage>
  );
}
