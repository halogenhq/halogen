import { avatarClass, type PresenceMember, initials } from '@halogenhq/core';
import type { LiveFields } from '@halogenhq/core/realtime';
import { createContext, useContext } from 'react';
import type { Presence } from '@/hooks/use-field-focus';
import { Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage } from '@/components/ui/avatar';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A group counts the members past it.
const SHOWN = 3;

// `label` names the group, and each member's tooltip their avatar.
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
    if (members.length === 0) return null;
    const rest = members.length - SHOWN;
    return (
        <AvatarGroup role="group" aria-label={label} className={className}>
            {members.slice(0, SHOWN).map((member) => (
                <Tooltip key={String(member.id)} type="label">
                    {/* An image, which the tooltip may name: a plain element may not take a name. */}
                    <TooltipTrigger render={<Avatar size={size} role="img" />}>
                        {member.avatarUrl && <AvatarImage src={member.avatarUrl} alt="" />}
                        <AvatarFallback aria-hidden="true" className={avatarClass(member.name)}>
                            {initials(member.name)}
                        </AvatarFallback>
                    </TooltipTrigger>
                    <TooltipContent>{member.name}</TooltipContent>
                </Tooltip>
            ))}
            {rest > 0 && <AvatarGroupCount className={cn(size === 'sm' && 'size-6 text-xs')}>+{rest}</AvatarGroupCount>}
        </AvatarGroup>
    );
}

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

export const LiveFieldsContext = createContext<LiveFields | null>(null);

// None outside a live record form.
export function useLiveFields() {
    return useContext(LiveFieldsContext);
}
