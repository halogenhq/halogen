import type { PresenceMember } from '@halogenhq/core';
import { createContext, useContext } from 'react';
import type { Presence } from '@/hooks/use-field-focus';
import { Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage } from '@/components/ui/avatar';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useInitials } from '@/hooks/use-initials';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** How many avatars a group shows before it counts the rest. */
const SHOWN = 3;

/**
 * The avatars of `members`, the others who have the record open or who are in one field, each an image named by its
 * tooltip, up to three and then a count of the rest, in a group that `label` names.
 */
export function PresenceAvatars({
    members,
    size = 'default',
    label,
    className,
}: {
    members: PresenceMember[];
    size?: 'default' | 'sm';
    label: string;
    className?: string;
}) {
    const initials = useInitials();
    if (members.length === 0) return null;
    const rest = members.length - SHOWN;
    return (
        <AvatarGroup role="group" aria-label={label} className={className}>
            {members.slice(0, SHOWN).map((member) => (
                <Tooltip key={String(member.id)} type="label">
                    {/* An image, which the tooltip may name: a plain element may not take a name. */}
                    <TooltipTrigger render={<Avatar size={size} role="img" />}>
                        {member.avatarUrl && <AvatarImage src={member.avatarUrl} alt="" />}
                        <AvatarFallback aria-hidden="true">{initials(member.name)}</AvatarFallback>
                    </TooltipTrigger>
                    <TooltipContent>{member.name}</TooltipContent>
                </Tooltip>
            ))}
            {rest > 0 && <AvatarGroupCount className={cn(size === 'sm' && 'size-6 text-xs')}>+{rest}</AvatarGroupCount>}
        </AvatarGroup>
    );
}

/** The others who have the record open, at the top of its edit form. */
export function RecordPresence({ presence }: { presence: Presence }) {
    const t = useTranslator();
    if (presence.members.length === 0) return null;
    return (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <PresenceAvatars members={presence.members} label={t('realtime.also_here')} />
            <span>{t('realtime.also_here')}</span>
        </div>
    );
}

/**
 * What a live record form tells each field's heading: the others in the field whose control's id is `id`, and who saved
 * a value of it that conflicts with the user's, whose choice `review` opens; and its collaborative fields, the record's
 * URL and presence channel, which their documents sync under.
 */
export type LiveFields = {
    focusedOn: (id: string) => PresenceMember[];
    conflictOf: (id: string) => { by?: PresenceMember } | undefined;
    review: () => void;
    record: { url: string; presence: string };
};

export const LiveFieldsContext = createContext<LiveFields | null>(null);

/** The live record form's word on its fields, or none outside one. */
export function useLiveFields() {
    return useContext(LiveFieldsContext);
}
