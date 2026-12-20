import type { Metadata } from "next";
import Link from "next/link";
import { JsonLd } from "@/components/JsonLd";
import { LegalPage } from "@/components/LegalPage";
import { links, routes } from "@/lib/content";
import { contactGraph, pageMeta } from "@/lib/seo";

const title = "Contact Pukaar";
// The <title> tag is longer than the visible heading so it carries what the page covers.
const metaTitle = "Contact Pukaar: GitHub issues and security advisories";
const description =
  "How to reach the maker of Pukaar. Use GitHub issues for bugs and questions and a private GitHub advisory for security problems. There is no support email yet.";

export const metadata: Metadata = pageMeta({ title: metaTitle, description, path: routes.contact, ownImage: true });

export default function ContactPage() {
  return (
    <>
      <JsonLd data={contactGraph(title, description)} />
      <LegalPage title={title} crumb="Contact">
        <p>
          Pukaar has no email address and no chat room for support yet. Every channel on this page is on GitHub.
        </p>

        <h2>Bugs and questions</h2>
        <p>
          Open an issue on <a href={links.issues}>GitHub</a>. The maker of Pukaar reads the issues. There is no promised response time.
        </p>
        <p>A good issue includes:</p>
        <ul>
          <li>the Pukaar version</li>
          <li>your laptop type and operating system</li>
          <li>what you expected to happen</li>
          <li>what happened instead</li>
          <li>the steps that lead to it</li>
        </ul>
        <p>Never paste a private key into an issue.</p>

        <h2>A security problem</h2>
        <p>
          Report it in private with a <a href={links.advisory}>GitHub security advisory</a>. Do not open a public issue for a vulnerability. The <Link href={routes.security}>security page</Link> explains what to report and what to expect.
        </p>

        <h2>What not to post in public</h2>
        <ul>
          <li>Your key file or your identity backup</li>
          <li>The password for a backup</li>
          <li>Any site secret</li>
          <li>Logs that hold real member data. Remove that data first.</li>
        </ul>

        <h2>Source, docs and releases</h2>
        <ul>
          <li><a href={links.repo}>Pukaar on GitHub</a></li>
          <li><a href={links.docs}>Documentation</a></li>
          <li><a href={links.release}>Release page</a></li>
          <li><Link href={routes.install}>Install</Link></li>
          <li><Link href={routes.about}>About Pukaar</Link></li>
        </ul>
      </LegalPage>
    </>
  );
}
