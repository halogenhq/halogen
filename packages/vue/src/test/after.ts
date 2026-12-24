import { nextTick } from 'vue';

// Runs what changes the page outside an event, and waits for Vue to draw it.
export async function after<Result>(change: () => Result): Promise<Awaited<Result>> {
    const result = await change();
    await nextTick();
    return result;
}
