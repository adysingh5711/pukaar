// All text for the /install page. Plain strings only, so JSON-LD (HowTo) can be built from it.
// In text, **double stars** mark a label shown in Basecamp and `backticks` mark code. Use plain() to strip them.
import { siteUrl } from "./site-url";

export const plain = (s: string) => s.replace(/\*\*/g, "").replace(/`/g, "");

export type InstallImage = { src: string; alt: string; w: number; h: number };

export type InstallStep = {
  id: string; // stable anchor id
  name: string;
  text: string;
  note?: string;
  image?: InstallImage;
  copyUrl?: string; // show a copy field for this value
  files?: { name: string; href: string; what: string }[];
  after?: { text: string; linkText: string; href: string }; // text holds linkText once
  paths?: { name: string; text: string }[]; // choices shown as a list
};

export const installVersion = "v0.4.2";

// Short link on this site. next.config.ts rewrites /basecamp to logos-repo.json in the repo.
export const installSourceUrl = `${siteUrl.replace(/\/$/, "")}/basecamp`;

const releases = "https://github.com/adysingh5711/pukaar/releases";
const basecampRelease = "https://github.com/logos-co/logos-basecamp/releases/tag/0.3.1";
const catalog = "https://github.com/logos-co/logos-modules-release/releases/download";
const repo = "https://github.com/adysingh5711/pukaar";
const security = `${repo}/blob/main/docs/security.md#keys-release-signing-and-reports`;

const shot = (file: string, alt: string): InstallImage => ({ src: `/install/${file}`, alt, w: 3116, h: 1892 });

const openBasecamp = shot(
  "shared-02-open-basecamp-home.png",
  "The Basecamp Welcome page, with Discover Applications and Manage Packages buttons at the top.",
);

export const installPage = {
  title: "Install Pukaar in Logos Basecamp",
  description:
    "Install Pukaar in Logos Basecamp 0.3.1 or higher. Add the Pukaar package source or install the files by hand. Screenshots for Apple silicon Macs and Linux.",
  path: "/install",
};

export const installHero = {
  label: "install",
  title: "Install Pukaar",
  lede: "Pukaar installs in Logos Basecamp 0.3.1 or higher. Pick one of two ways: add the Pukaar package source, or install the package files by hand.",
  version: `Version ${installVersion}`,
  related: [
    { label: "Back to the home page", href: "/" },
  ],
  jump: [
    { label: "Before you start", href: "#needs" },
    { label: "Way 1: package source", href: "#source" },
    { label: "Way 2: by hand", href: "#hand" },
    { label: "After you install", href: "#after" },
    { label: "If something goes wrong", href: "#help" },
  ],
};

export const installNeeds = {
  id: "needs",
  label: "before you start",
  title: "Before you start",
  items: [
    {
      name: "Logos Basecamp 0.3.1 or higher.",
      text: "Download it first, then open it.",
      link: { label: "Download Basecamp 0.3.1", href: basecampRelease },
    },
    {
      name: "A Mac with Apple silicon, or 64-bit Linux.",
      text: "Linux can be Intel, AMD or ARM. Intel Macs and Windows are not supported. If Basecamp shows `Package does not contain variant for platform: darwin-x86_64`, the computer is not supported.",
    },
    {
      name: "An internet link.",
      text: "Sites with no internet are not supported yet. A LAN relay is planned.",
    },
    {
      name: "The site id, if you are joining a site.",
      text: "The admin gives it to you.",
    },
  ],
  soon: "Coming soon: a phone path. No date yet.",
};

export const installWaySource = {
  id: "source",
  label: "Way 1",
  title: "Add the Pukaar package source",
  card: {
    name: "Add the package source",
    tag: "Recommended",
    text: "Fewest steps to update later. Basecamp fetches every module for you.",
  },
  intro:
    "The package source is a small file, logos-repo.json, that tells Basecamp where the Pukaar package list is. Basecamp then installs Pukaar and the three modules it depends on: delivery_module, storage_module and chat_module.",
  steps: [
    {
      id: "source-copy-link",
      name: "Copy the Pukaar source link",
      text: "You will paste this link into Basecamp in step 5.",
      copyUrl: installSourceUrl,
    },
    {
      id: "source-open-basecamp",
      name: "Open Basecamp, then Manage Packages",
      text: "Start Basecamp. On the Welcome page, choose **Manage Packages**.",
      image: openBasecamp,
    },
    {
      id: "source-manage-repositories",
      name: "Choose Manage Repositories",
      text: "The **Package Manager** opens. Choose **Manage Repositories** at the top right of the package list.",
      image: shot(
        "source-03-manage-repositories.png",
        "The Package Manager page. The Manage Repositories button, next to Install Local Package and Reload, is outlined in orange.",
      ),
    },
    {
      id: "source-add-repository-box",
      name: "Click the Add a repository box",
      text: "Settings opens on **Package Repositories**. Under **Add a repository**, click the empty box.",
      image: shot(
        "source-04-repositories-empty-field.png",
        "Settings, Package Repositories. The Add a repository box is empty and has the cursor in it. Only the Logos Official repository is listed.",
      ),
    },
    {
      id: "source-paste-link",
      name: "Paste the link and choose Add",
      text: "Paste the link from step 1, then choose **Add**.",
      image: shot(
        "source-05-paste-repo-link.png",
        "The Add a repository box now holds the Pukaar link ending in logos-repo.json, and the Add button is active.",
      ),
    },
    {
      id: "source-check-listed",
      name: "Check that Pukaar is listed",
      text: "**Pukaar** now shows under **Logos Official**, switched on (**Enabled**).",
      image: shot(
        "source-06-repo-added.png",
        "The repository list now shows two entries: Logos Official and Pukaar, both marked Enabled.",
      ),
    },
    {
      id: "source-open-applications",
      name: "Open Applications",
      text: "In the left bar, choose the **Applications** icon, the first of the three icons at the bottom.",
      image: shot(
        "source-07-open-applications.png",
        "The pointer rests on the first icon at the bottom of the left bar, and a label reads Applications.",
      ),
    },
    {
      id: "source-find-pukaar",
      name: "Find Pukaar and click it",
      text: "Pukaar has its own group at the bottom of the list, marked **INSTALL**. If it is not there yet, wait for the list to refresh, or choose **Reload**.",
      image: shot(
        "source-08-find-pukaar.png",
        "The Applications page. A Pukaar group at the bottom holds one green PU icon marked INSTALL.",
      ),
    },
    {
      id: "source-install-pukaar",
      name: "Choose Install",
      text: "A window called **Add Application** lists the packages Pukaar needs. Choose **Install** and accept. Basecamp installs Pukaar and the modules it needs. Then go to After you install.",
      note: "**Unsigned warning.** If Basecamp warns that the package is not signed or not trusted, read the warning before you accept.",
      image: shot(
        "source-09-install-pukaar.png",
        "The Add Application window for Pukaar, with an orange Install button and a list of required packages below it.",
      ),
    },
  ] satisfies InstallStep[],
};

export const installWayHand = {
  id: "hand",
  label: "Way 2",
  title: "Install Pukaar by hand",
  card: {
    name: "Install by hand",
    tag: "",
    text: "Use it if you cannot add a source. Download five files, then install each one.",
  },
  intro: "Download the five package files, then install each one from the Package Manager.",
  steps: [
    {
      id: "hand-download-files",
      name: "Download the five files",
      text: "Install them in this order. Skip any module that Basecamp already has.",
      files: [
        { name: "delivery_module-0.4.0.lgx", href: `${catalog}/delivery_module-v0.4.0/delivery_module-0.4.0.lgx`, what: "sends your messages" },
        { name: "storage_module-3.0.2.lgx", href: `${catalog}/storage_module-v3.0.2/storage_module-3.0.2.lgx`, what: "keeps files" },
        { name: "chat_module-0.3.0.lgx", href: `${catalog}/chat_module-v0.3.0/chat_module-0.3.0.lgx`, what: "private chats" },
        { name: "pukaar-core.lgx", href: `${releases}/latest/download/pukaar-core.lgx`, what: "Pukaar core" },
        { name: "pukaar-ui.lgx", href: `${releases}/latest/download/pukaar-ui.lgx`, what: "the Pukaar screens" },
      ],
      after: {
        text: "The first three come from the official Logos module catalog. The last two come from the Pukaar releases page.",
        linkText: "Pukaar releases page",
        href: `${releases}/latest`,
      },
    },
    {
      id: "hand-check-files",
      name: "Check the Pukaar files (optional)",
      text: "Compare pukaar-core.lgx and pukaar-ui.lgx with the SHA256SUMS file on the releases page. The packages are signed, and Basecamp does not enforce signatures yet.",
      after: {
        text: "The security notes show how to verify the signatures.",
        linkText: "security notes",
        href: security,
      },
    },
    {
      id: "hand-open-basecamp",
      name: "Open Basecamp, then Manage Packages",
      text: "Start Basecamp. On the Welcome page, choose **Manage Packages**.",
      image: openBasecamp,
    },
    {
      id: "hand-install-local-package",
      name: "Choose Install Local Package",
      text: "In the **Package Manager**, choose **Install Local Package**, then pick the first file. Repeat for each file, in the order above. Install the core package before the UI package. Then go to After you install.",
      image: shot(
        "hand-03-install-local-package.png",
        "The Package Manager page. The Install Local Package button sits at the top right of the package list, left of Reload and Manage Repositories.",
      ),
    },
  ] satisfies InstallStep[],
};

export const installWays = {
  id: "install",
  label: "two ways",
  title: "Choose how to install",
  lede: "Pick one way. Both are shown in full below.",
  ways: [installWaySource, installWayHand],
};

export const installAfter = {
  id: "after",
  label: "after you install",
  title: "After you install",
  steps: [
    { id: "after-quit", name: "Quit Basecamp completely", text: "Closing the window is not enough." },
    {
      id: "after-start",
      name: "Start Basecamp again",
      text: "Delivery keeps the network it was first started with, so a full restart is the only way it picks up the right one.",
    },
    {
      id: "after-open",
      name: "Open Pukaar and choose a path",
      text: "Choose one of three paths.",
      paths: [
        { name: "Create a site", text: "Click **Create a site**, fill in the form and click **Create site**." },
        {
          name: "Join a site",
          text: "Paste the site id under **Join a site**. Read your fingerprint aloud so the admin can approve you.",
        },
        { name: "Restore your identity", text: "Click **Restore your identity** to bring back an exported identity on a new install." },
      ],
    },
  ] satisfies InstallStep[],
  expectTitle: "What to expect",
  expect: [
    "A new site opens on an empty Issue Tracker. It has no reports until someone files one.",
    "A joining member sees **Waiting for site data** first. This can take up to a minute. If it lasts, check the site id.",
    "Then the member sees **Waiting for the admin to approve you** and the fingerprint.",
    "A member can report, meet and message only after an admin approves.",
    "It worked when the Pukaar pages open and the sidebar does not say **offline**.",
  ],
};

export const installHelp = {
  id: "help",
  label: "help",
  title: "If something goes wrong",
  items: [
    {
      problem: "The sidebar says **offline: messages aren't reaching the network**.",
      fix: "Delivery takes Pukaar's messages but cannot get them out. Open the Basecamp log and look for `Failed to send message`. Then make sure you have an internet link.",
    },
    {
      problem: "Messages do not arrive after an upgrade.",
      fix: "Quit Basecamp fully and start it again. Delivery keeps its old network until then.",
    },
    {
      problem: "Two members cannot see each other.",
      fix: "Make sure every device runs a Pukaar build on the same network, `logos.dev`.",
    },
    {
      problem: "Two people on one machine share one identity.",
      fix: "One Basecamp profile holds one Pukaar identity. Give each person their own profile. The helper script `scripts/basecamp.sh` works on macOS only.",
    },
    {
      problem: "Basecamp shows `Package does not contain variant for platform: darwin-x86_64`.",
      fix: "Your computer is not supported. Pukaar runs on a Mac with Apple silicon and on 64-bit Linux.",
    },
    {
      problem: "Chat does not start.",
      fix: "Chat needs the Logos key service to start.",
    },
  ],
};

export const installLimits = {
  id: "limits",
  label: "limits",
  title: "Known limits",
  items: [
    "Intel Macs and Windows are not supported.",
    "There is no phone path yet. It is coming soon, with no date.",
    "Sites with no internet are not supported yet.",
    "Messages travel over the Logos Delivery development network, logos.dev.",
  ],
};

export const installFooter = {
  question: {
    text: "Questions about what Pukaar is, what it costs or how a fix closes?",
    linkText: "See the questions on the home page.",
    href: "/#faq",
  },
  text: "Source code and full notes:",
  links: [
    { label: "Install and run", href: `${repo}/blob/main/docs/install-and-run.md` },
    { label: "github.com/adysingh5711/pukaar", href: repo },
  ],
};
