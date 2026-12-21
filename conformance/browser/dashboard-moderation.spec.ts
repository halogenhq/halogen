// Moderating from the dashboard: the pending comments' widget opens the tab the admin picks; its Approve opens the
// modal that reads the comment, which the queue's list serves, and the run reloads the widget alone, with no other
// widget loading again; and Mark as spam, run on one row after another, keeps the page and its widgets where they are.
// It files three pending comments from readers named for the run, approves one and marks the others as spam.
import type { Page, Request } from "@playwright/test";

import { expect, records, staff, test, toast } from "./support";

test.use({ storageState: staff("admin") });

/** Files a pending comment from `name` on a seeded post. */
async function filePending(page: Page, name: string) {
  await page.goto("/admin/forge/comments/create");
  await page.getByRole("combobox", { name: "Post", exact: true }).fill("React 19 in practice");
  await page.getByRole("option", { name: "React 19 in practice", exact: true }).click();
  await page.getByLabel("Author name", { exact: true }).fill(name);
  await page
    .getByLabel("Author email", { exact: true })
    .fill(`${name.toLowerCase().replaceAll(" ", ".")}@example.net`);
  await page.getByLabel("Body", { exact: true }).fill(`A question from ${name}.`);
  await page.getByRole("combobox", { name: "Status", exact: true }).click();
  await page.getByRole("option", { name: "Pending", exact: true }).click();
  await page.getByRole("button", { name: "Create", exact: true }).click();
  await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);
}

/**
 * The props that the dashboard's requests from now on reload, each request's comma-separated list. It reads them with
 * `allHeaders()`, since `headers()` leaves some of a request's headers out.
 */
function reloads(page: Page) {
  const seen: Promise<string>[] = [];
  const listen = (request: Request) => {
    if (new URL(request.url()).pathname !== "/admin/forge") return;
    seen.push(
      request.allHeaders().then((headers) => headers["x-inertia-partial-data"] ?? "the whole page"),
    );
  };
  page.on("request", listen);
  return seen;
}

test("the pending comments are moderated from the dashboard without reloading it", async ({
  page,
  run,
}) => {
  const [first, ...others] = ["one", "two", "three"].map(
    (reader) => `Dashboard reader ${run} ${reader}`,
  );
  for (const reader of [first, ...others]) await filePending(page, reader);
  await page.goto("/admin/forge");
  const widget = page.getByRole("region", { name: "Pending comments" });
  const tabs = widget.getByRole("tablist");
  const rows = records(widget.getByRole("table", { name: "Pending comments" }));

  for (const [tab, status] of [
    ["Approved", "Approved"],
    ["Spam", "Spam"],
    ["Pending", "Pending"],
  ]) {
    await tabs.getByRole("tab", { name: tab }).click();
    await expect(tabs.getByRole("tab", { name: tab }), `the ${tab} tab opens`).toHaveAttribute(
      "aria-selected",
      "true",
    );
    // The widget's status is no select: its moderation is the row's actions.
    await expect(
      rows.first().getByRole("cell", { name: status, exact: true }),
      `and lists its comments`,
    ).toBeVisible();
  }

  await widget.getByRole("textbox", { name: "Search" }).fill(run);
  await expect(rows, "the search finds the comments of the run").toHaveCount(3);
  const seen = reloads(page);

  await rows
    .filter({ hasText: first })
    .getByRole("button", { name: "Approve", exact: true })
    .click();
  const approve = page.getByRole("dialog", { name: `Approve ${first}'s comment?` });
  await expect(approve, "the modal reads the comment from the queue's list").toContainText(
    `A question from ${first}.`,
  );
  await approve.getByRole("button", { name: "Approve", exact: true }).click();
  await expect(toast(page, "Comment approved."), "the run shows its toast").toBeVisible();
  await expect(rows, "the approved comment leaves the Pending tab").toHaveCount(2);

  for (const reader of others) {
    await rows
      .filter({ hasText: reader })
      .getByRole("button", { name: "Mark as spam", exact: true })
      .click();
    await expect(
      rows.filter({ hasText: reader }),
      "the comment marked as spam leaves the tab",
    ).toHaveCount(0);
  }
  await expect(
    toast(page, "Comment marked as spam.").first(),
    "the runs show their toasts",
  ).toBeVisible();
  await expect(
    page.getByRole("status", { name: /^Loading / }),
    "no widget loads again",
  ).toHaveCount(0);
  expect(
    (await Promise.all(seen)).filter((props) => !props.split(",").includes("widget:pending-comments")),
    "the runs reload the widget alone, never the whole dashboard or its other widgets",
  ).toEqual([]);
});
