import { typeMergeTag, type MergeTag } from '@halogenhq/core';
import { BracesIcon } from 'lucide-react';
import { useRef, useState } from 'react';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { InputGroupButton } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';

// Inserts a tag at the caret of the text input that `inputId` names, which takes the focus back to type on. Closed
// without a tag, the menu gives it to its button.
export function MergeTagsMenu({ inputId, tags }: { inputId: string; tags: MergeTag[] }) {
    const t = useTranslator();
    const [button, setButton] = useState<HTMLButtonElement | null>(null);
    const inserted = useRef<HTMLInputElement>(null);
    const insert = (tag: MergeTag) => {
        const input = document.getElementById(inputId) as HTMLInputElement;
        typeMergeTag(input, tag);
        inserted.current = input;
    };
    return (
        <DropdownMenu onOpenChange={(open) => open && (inserted.current = null)}>
            <DropdownMenuTrigger
                ref={setButton}
                render={<InputGroupButton size="icon-xs" aria-label={t('forms.fields.editor.merge_tags')} />}
            >
                <BracesIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent
                anchor={button?.closest<HTMLElement>('[data-slot=input-group]')}
                align="end"
                className="w-auto min-w-48"
                finalFocus={() => inserted.current ?? button}
            >
                <DropdownMenuGroup>
                    {tags.map((tag) => (
                        <DropdownMenuItem key={tag.name} onSelect={() => insert(tag)}>
                            {tag.label}
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
