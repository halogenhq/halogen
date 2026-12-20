// The venues' list, which the browser holds whole, adds up the seats of the venues that its search leaves, with no
// request. It creates nothing.
import type { Locator } from "@playwright/test";

import { expect, staff, test } from "./support";

test.use({ storageState: staff("viewer") });

/** The seats of the venues that `cards` show, as each card writes them. */
async function seats(cards: Locator) {
  const texts = await cards.allInnerTexts();
  return texts.reduce(
    (total, text) => total + Number(text.match(/([\d,]+) seats/)![1].replaceAll(",", "")),
    0,
  );
}

test("the venues' seats add up in the browser over those that the search finds", async ({
  page,
}) => {
  await page.goto("/admin/forge/venues");
  const cards = page.getByRole("list", { name: "Venues" }).getByRole("listitem");
  const total = page.getByRole("region", { name: "All venues" }).getByRole("definition");
  await expect(cards.first()).toBeVisible();
  await expect(total).toHaveText(`${(await seats(cards)).toLocaleString("en-US")} seats`);
  const every = await seats(cards);

  const requests: string[] = [];
  page.on(
    "request",
    // The page's realtime connection authorizes its channels on its own; any other request would come from the search.
    (request) =>
      ["fetch", "xhr"].includes(request.resourceType()) &&
      !request.url().endsWith("/broadcasting/auth") &&
      requests.push(`${request.method()} ${request.url()}`),
  );
  await page.getByRole("textbox", { name: "Search", exact: true }).fill("Hanoi");
  await expect(page).toHaveURL(/search=Hanoi/);
  await expect
    .poll(() => seats(cards), "the search leaves the venues of Hanoi")
    .toBeLessThan(every);
  await expect(total).toHaveText(`${(await seats(cards)).toLocaleString("en-US")} seats`);
  expect(requests, "the browser adds the seats up itself").toEqual([]);
});
