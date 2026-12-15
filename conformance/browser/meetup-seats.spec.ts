// The meetup form's seats: the callout that warns the organiser once the sponsors' reserved seats reach the capacity,
// a condition that compares two fields in the browser, without a request. It creates nothing.
import { expect, staff, test } from "./support";

test.use({ storageState: staff("moderator") });

test("a meetup's callout warns once the reserved seats reach the capacity", async ({ page }) => {
  let requests: string[] = [];
  page.on(
    "request",
    // The venue's select loads its options on its own, and the page's realtime connection authorizes its channels once it
    // opens, after the page has loaded; any other request would come from the seats.
    (request) =>
      ["fetch", "xhr"].includes(request.resourceType()) &&
      !request.url().includes("/fields/venue_id/options") &&
      !request.url().endsWith("/admin/forge/broadcasting/auth") &&
      requests.push(`${request.method()} ${request.url()}`),
  );

  // The page's clock, which the check that no request follows runs on.
  await page.clock.install();
  await page.goto("/admin/forge/meetups/create");
  const capacity = page.getByLabel("Capacity", { exact: true });
  const reserved = page.getByLabel("Reserved seats", { exact: true });
  // The heading starts with its status, which screen readers read in the moderator's language.
  const callout = page.getByRole("heading", { name: /Sponsors hold every seat$/ });
  await capacity.waitFor();
  await expect(callout, "an unlimited meetup has no warning").toBeHidden();

  requests = [];
  await capacity.fill("40");
  await reserved.fill("39");
  await expect(callout, "a seat is left for the public").toBeHidden();
  await reserved.fill("40");
  await expect(callout, "the sponsors hold every seat").toBeVisible();
  await capacity.fill("60");
  await expect(callout, "a larger room frees seats").toBeHidden();
  await capacity.fill("");
  await expect(callout, "an unlimited meetup compares with nothing").toBeHidden();
  await page.clock.runFor(300);
  expect(requests, "the callout follows the fields without a request").toEqual([]);
});
