import Section from './section.vue';

export { ASIDE_COLUMN, CARD_COLUMN, useInCard, type SectionVariant } from './context';
export { default as InCard } from './in-card.vue';
export { default as SectionBody } from './section-body.vue';
export { default as SectionCard } from './section-card.vue';
export { Section };
export type SectionProps = InstanceType<typeof Section>['$props'];
