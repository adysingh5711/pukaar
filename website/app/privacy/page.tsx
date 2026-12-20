import type { Metadata } from "next";
import Link from "next/link";
import { LegalPage } from "@/components/LegalPage";
import { links, routes } from "@/lib/content";
import { pageMeta } from "@/lib/seo";
import { ahrefsKey, gaId } from "@/lib/site-url";

export const metadata: Metadata = pageMeta({
  title: "Pukaar privacy policy",
  description:
    "What the Pukaar website and app do with your data. The website uses Google Analytics, which sets cookies. The app keeps its data on member devices.",
  path: routes.privacy,
  ownImage: true,
});

export default function PrivacyPage() {
  return (
    <LegalPage title="Privacy policy">
      <p>
        This policy covers two things. The first is this website. The second is the Pukaar app. We wrote it to match what the website and the app do today.
      </p>

      <h2>Who we are</h2>
      <p>
        We are the maintainers of the Pukaar open-source project. We are not a company. You can reach us through <a href={links.issues}>GitHub issues</a>. Issues are public, so never post private data in one.
      </p>

      <h2>This website</h2>
      <p>The website is a plain information site. It has no accounts, no forms and no comments. It collects this much and no more:</p>
      <ul>
        {gaId ? (
          <li>It sets no cookies of its own. Google Analytics is on and does set cookies. See the section on Google Analytics below.</li>
        ) : (
          <li>It sets no cookies and stores nothing in your browser.</li>
        )}
        <li>It runs no advertising. The only measuring tools are the ones named in the next sections.</li>
        <li>It has no third-party embeds.{gaId || ahrefsKey ? " Every image comes from this site." : " Every image and script comes from this site."}</li>
        <li>
          Fonts come from this site as well. The build downloads them from Google Fonts once and then serves them itself. Your browser never contacts Google for them.
        </li>
      </ul>

      <h2>Our host</h2>
      <p>
        <a href="https://vercel.com">Vercel</a> hosts the website at pukaar-logos.vercel.app. Vercel handles standard request data when you load a page. That includes your IP address, your browser user agent, the page you asked for and the time. The site code does not read or store this data. Read the{" "}
        <a href="https://vercel.com/legal/privacy-notice">Vercel privacy policy</a> to learn how Vercel treats it.
      </p>

      <h2>Page views and page speed</h2>
      <p>
        We use Vercel Web Analytics and Vercel Speed Insights. Web Analytics counts page views. It shows which pages people read and which sites send them here. Speed Insights measures how fast pages load. Neither tool uses cookies. Neither tool follows you from site to site. We see totals and not individual people. Read how Vercel handles the data for{" "}
        <a href="https://vercel.com/docs/analytics/privacy-policy">Web Analytics</a> and{" "}
        <a href="https://vercel.com/docs/speed-insights/privacy-policy">Speed Insights</a>.
      </p>
      {ahrefsKey && (
        <p>
          Ahrefs Web Analytics also counts visits. Ahrefs says it uses no cookies and does not store IP addresses with the analytics data. Read the{" "}
          <a href="https://help.ahrefs.com/en/articles/10247870-about-ahrefs-web-analytics">Ahrefs Web Analytics help page</a>.
        </p>
      )}
      {gaId && (
        <>
          <h2>Google Analytics</h2>
          <p>
            This website also uses Google Analytics to count visits. Google Analytics sets cookies in your browser. It sends your IP address, your device details and the pages you read to Google. We use the results only to see which pages help people. You can stop it by blocking cookies or by using a browser add-on that blocks Google Analytics. Read the{" "}
            <a href="https://policies.google.com/privacy">Google privacy policy</a>.
          </p>
        </>
      )}

      <h2>Links to other sites</h2>
      <p>
        The website links to GitHub, Logos and other sites. When you follow a link, that site sees your visit and applies its own policy. See the{" "}
        <a href="https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement">GitHub privacy statement</a>.
      </p>

      <h2>The Pukaar app</h2>
      <p>
        The app runs on your own computer inside Logos Basecamp. It is local-first. Your reports, chats and files sit on your device. This section describes the pilot, version 0.4.2. The pilot is unaudited.
      </p>
      <ul>
        <li>We run no server that receives your app data. The app has no analytics and no telemetry.</li>
        <li>
          Every action is signed by its author. The app syncs signed actions between members over Logos Delivery. No company server holds the only copy.
        </li>
        <li>
          Signed events are not encrypted. Anyone who joins a site channel with the public site id can read its reports, notes and comments. They also see the author key and the LEZ account.
        </li>
        <li>The member list is public on LEZ. It shows the LEZ account, Pukaar key and role of each member.</li>
        <li>
          Profiles and showcase projects are encrypted for the members of a site. Private chat goes through the Logos chat module and not through Pukaar. Meeting backups are encrypted and sit in Logos Storage.
        </li>
        <li>
          The app adds nothing at the network layer. Other peers on Delivery and Storage can see network addresses and the times you send.
        </li>
        <li>
          When you add a GitHub repository to the showcase, your app asks GitHub for its description, README and preview card. GitHub sees that request from your device.
        </li>
      </ul>

      <h2>Nothing is deleted</h2>
      <p>
        Nobody can edit or delete a signed event. That includes us. Every member keeps a copy. If an admin removes a member, the events of that member stop counting on the board, but they stay in every copy. Think before you post.
      </p>

      <h2>Your identity key</h2>
      <p>
        Your identity is a key file on your disk. On Mac and Linux the app writes it so that only your user can read it. The file is not encrypted. Anyone who copies it can sign as you. The identity backup you export from the Profile page is sealed with a password. Read the <a href={links.security}>security document</a> for the full list of what still leaks.
      </p>

      <h2>Your choices</h2>
      <ul>
        <li>You can leave a site from your Profile page.</li>
        <li>You can mark your profile as private. That hides your bio and links from other members only inside the app.</li>
        <li>You can read the source code of the website and the app on <a href={links.repo}>GitHub</a>.</li>
      </ul>

      <h2>Changes to this policy</h2>
      <p>We change the date at the top of this page whenever we change the policy.</p>

      <h2>Contact</h2>
      <p>
        Ask privacy questions in <a href={links.issues}>GitHub issues</a>. To report a security problem, follow the steps on the <Link href={routes.security}>security page</Link>.
      </p>
    </LegalPage>
  );
}
