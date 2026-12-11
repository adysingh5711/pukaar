// What works now and what is planned. One source for the home page.
// Wording follows docs/idea-docs/Pukaar-Website-Communications-Program.md, section 2.

export type StatusState = "shipped" | "limited" | "planned";

export const statusLabels: Record<StatusState, string> = {
  shipped: "Shipped",
  limited: "Limited",
  planned: "Planned",
};

export const status: { item: string; state: StatusState; note: string }[] = [
  {
    item: "Report, claim, confirm, reopen",
    state: "shipped",
    note: "Covered by automated tests.",
  },
  {
    item: "Sync over Logos Delivery",
    state: "shipped",
    note: "Runs on the logos.dev development network. Needs an internet link.",
  },
  {
    item: "Private chat and group chat",
    state: "shipped",
    note: "Shipped in v0.4.0 and end-to-end encrypted. Needs the Logos key service to start. The chat screens are not yet tested live.",
  },
  {
    item: "Meetings and meeting backup",
    state: "shipped",
    note: "The backup on Logos Storage is not yet tested with Pukaar.",
  },
  {
    item: "Showcase",
    state: "shipped",
    note: "Visible only to members of the site.",
  },
  {
    item: "Checkpoint anchored on LEZ",
    state: "limited",
    note: "Runs on a local LEZ v0.4.1 test chain only. The program is not deployed on the public testnet yet, so a testnet anchor is planned. A public anchor will cost a small fee in the LEZ token. The app does not read LEZ and never says an anchor is verified.",
  },
  {
    item: "Phone path",
    state: "planned",
    note: "Coming soon. Planned in level 3. No date yet.",
  },
];
