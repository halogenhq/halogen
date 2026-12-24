import type { ConversationMessage, ToolMessagePart } from '@halogenhq/core';

type Block = { type: 'text'; text: string; streaming: boolean } | { type: 'steps'; calls: ToolMessagePart[] };

// The message's texts and its runs of calls, in order. A call that waits for an answer is in the card, not among the
// steps, and one that shows a screen ends its run, so that the screen follows its line.
export function blocksOf({ parts }: ConversationMessage): Block[] {
    const blocks: Block[] = [];
    let open = false;
    for (const part of parts) {
        if (part.type === 'text' && part.text.trim() !== '') {
            blocks.push({ type: 'text', text: part.text, streaming: part.state === 'streaming' });
            open = false;
        } else if (part.type === 'dynamic-tool' && part.state !== 'approval-requested') {
            const last = blocks.at(-1);
            if (open && last?.type === 'steps') last.calls.push(part);
            else blocks.push({ type: 'steps', calls: [part] });
            open = !(part.output && 'screen' in part.output);
        }
    }
    return blocks;
}
