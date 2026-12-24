<script setup lang="ts">
import { ref } from "vue";
import DashboardFilterTrigger from "./dashboard-filter-trigger.vue";
import FiltersForm from "./filters-form.vue";
import { visit, type DashboardFiltersProps } from "./props";
import { Button } from "@/components/patterns/button";
import SubmitButton from "@/components/submit-button.vue";
import { applied } from "@/components/widgets/dashboard-filters-loading";
import { useIsBelow } from "@/lib/use-breakpoint";
import { useTranslator } from "@/lib/i18n";

// The row of filters under the page header's title, which the server validates from the query string before any widget
// reads them. A phone shows the Filters button instead, so that the widgets start on the first screen.
const props = defineProps<DashboardFiltersProps>();

const t = useTranslator();
const phone = useIsBelow("sm");
const resetCount = ref(0);

function reset() {
  visit(props.dashboard, {});
  resetCount.value += 1;
}
</script>

<template>
  <DashboardFilterTrigger v-if="phone" v-bind="props" />
  <FiltersForm v-else :key="JSON.stringify([values, resetCount])" v-bind="props" inline>
    <SubmitButton variant="outline">{{ t("widgets.filters.apply") }}</SubmitButton>
    <Button
      v-if="Object.keys(applied(values)).length > 0"
      type="button"
      variant="ghost"
      @click="reset"
    >
      {{ t("widgets.filters.reset") }}
    </Button>
  </FiltersForm>
</template>
