import type { AssistantPanel } from '@halogenhq/core';
import { draftQuestion } from '@halogenhq/core/assistant-context';

// The assistant's code, which a control starts as the pointer presses it or the focus reaches it.
export const load = () => import('@/components/assistant/assistant.svelte');

export type Owner = { toggle: () => void; reach: () => void; ask: () => void };

export const owners = new Set<Owner>();

// Opens the assistant beside the page, or closes it, as the top bar's button does.
export function toggleAssistant(): void {
    void load();
    owners.forEach((owner) => owner.toggle());
}

// Opens the assistant, gives its composer the focus when the focus is elsewhere, or closes it when the focus is in it,
// as its shortcut does. The command palette's item, which gives the focus back to the page first, never closes it.
export function reachAssistant(): void {
    void load();
    owners.forEach((owner) => owner.reach());
}

// Opens the assistant with the question in its composer, for the user to send.
export function askInAssistant(question: string): void {
    void load();
    draftQuestion(question);
    owners.forEach((owner) => owner.ask());
}

export const keysOf = (assistant: AssistantPanel) => assistant.keyBindings ?? 'mod+j';
