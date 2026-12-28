import type { ConversationMessage, ToolMessagePart } from './contract.gen';

type Block = { type: 'text'; text: string; streaming: boolean } | { type: 'steps'; calls: ToolMessagePart[] };

// The message's texts and its runs of calls, in order. A call that waits for an answer is in the card, not among the
// steps, and one that shows a screen ends its run, so that the screen follows its line.
/** @internal */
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

// The newest part of an answer that shows how it goes: its text as it comes, or a call that runs.
/** @internal */
export function showsProgress(message: ConversationMessage | undefined): boolean {
    const part = message?.role === 'assistant' ? message.parts.at(-1) : undefined;
    return (
        (part?.type === 'text' && part.state === 'streaming') ||
        (part?.type === 'dynamic-tool' && (part.state === 'input-available' || part.state === 'approval-responded'))
    );
}
