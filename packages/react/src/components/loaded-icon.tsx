import type { LucideProps } from 'lucide-react';
import { DynamicIcon, iconNames, type IconName } from 'lucide-react/dynamic';
import type { ReactNode } from 'react';
import { Loading } from '@/components/suspense';

const names = new Set<string>(iconNames);

type Props = LucideProps & { name: string; missing: ReactNode; loading: ReactNode };

// The drawing loads after this chunk, and counts as loading meanwhile.
export function LoadedIcon({ name, missing, loading, ...props }: Props) {
    if (!names.has(name)) return missing;
    return (
        <DynamicIcon
            name={name as IconName}
            fallback={() => (
                <>
                    {loading}
                    <Loading />
                </>
            )}
            {...props}
        />
    );
}
