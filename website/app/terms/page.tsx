import type { Metadata } from "next";
import Link from "next/link";
import { LegalPage } from "@/components/LegalPage";
import { links, routes } from "@/lib/content";
import { pageMeta } from "@/lib/seo";

export const metadata: Metadata = pageMeta({
  title: "Pukaar terms of use: open source, no warranty",
  description:
    "The terms for using the Pukaar website and app. Pukaar is open source under MIT or Apache-2.0, comes with no warranty and is an unaudited pilot.",
  path: routes.terms,
  ownImage: true,
});

export default function TermsPage() {
  return (
    <LegalPage title="Terms of use">
      <p>
        These terms cover this website and the Pukaar app. If you use either, you agree to them. If you do not agree, do not use them.
      </p>

      <h2>Who we are</h2>
      <p>
        We are the maintainers of the Pukaar open-source project. We are not a company. You can reach us through <a href={links.issues}>GitHub issues</a>.
      </p>

      <h2>The software licence</h2>
      <p>
        Pukaar is open source. You can use it under the <a href={`${links.repo}/blob/main/LICENSE-MIT`}>MIT licence</a> or the{" "}
        <a href={`${links.repo}/blob/main/LICENSE-APACHE`}>Apache licence 2.0</a>, at your option. If these terms and a licence disagree about the software, the licence wins.
      </p>

      <h2>No warranty</h2>
      <p>
        We provide the website and the app as they are. We give no warranty of any kind, express or implied. We do not promise that they will work, stay available or fit your purpose. The licences also limit our liability. You use Pukaar at your own risk.
      </p>

      <h2>Pilot and unaudited</h2>
      <p>Pukaar is a pilot, version 0.4.2. Please keep these limits in mind.</p>
      <ul>
        <li>No one has audited the app or its on-chain program for security.</li>
        <li>The key file on your disk is not encrypted.</li>
        <li>The app runs on Mac and Linux laptops only. It syncs over a Logos development network.</li>
        <li>Features can change or break between versions.</li>
        <li>
          The app records what members say about a fix. It cannot prove that a fault was physically repaired. The app is not an emergency service. Never use it to report danger to life.
        </li>
      </ul>

      <h2>Your keys and your content</h2>
      <p>
        You hold your own keys. We cannot recover a lost key or a lost identity. Export a backup and keep it safe. You are responsible for anything signed with your key.
      </p>
      <p>
        You are also responsible for what you post. Post only what you have the right to share. Nobody can edit or delete a signed event, and other members keep copies. Site admins decide who joins their site. We do not.
      </p>

      <h2>Using the website</h2>
      <p>You must use the website lawfully. You must not:</p>
      <ul>
        <li>attack it, overload it or try to break into it</li>
        <li>use it to harm other people</li>
        <li>pretend that you speak for the project or for its maintainers</li>
      </ul>
      <p>
        If you find a security flaw, follow the steps on the <Link href={routes.security}>security page</Link>.
      </p>

      <h2>Third-party services</h2>
      <p>
        Pukaar relies on other services. These include <a href={links.repo}>GitHub</a>, <a href={links.logos}>Logos</a> and Logos Basecamp, Delivery, Storage and LEZ. Vercel hosts the website. Each service has its own terms. We do not control them and we are not responsible for them.
      </p>

      <h2>Changes to these terms</h2>
      <p>We can change these terms. We update the date at the top of this page when we do. If you keep using Pukaar after a change, you accept the new terms.</p>

      <h2>Contact</h2>
      <p>
        Ask questions about these terms in <a href={links.issues}>GitHub issues</a>. Issues are public.
      </p>
    </LegalPage>
  );
}
