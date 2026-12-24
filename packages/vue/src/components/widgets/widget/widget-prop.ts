import type { Widget } from "@halogenhq/core";

export function widgetProp(name: string) {
  return `widget:${name}`;
}

export const showsTable = ({ component }: Widget) =>
  component === "TableWidget" || component === "CalendarWidget";
