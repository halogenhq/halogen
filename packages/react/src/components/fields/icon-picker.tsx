import {
    errorId,
    type FieldProps,
    type Icon as IconName,
    iconLabel,
    type IconOptions,
    type IconPicker,
} from '@halogenhq/core';
import { iconGrid } from '@halogenhq/core/icon-grid';
import { announce } from '@ui-sdk/core';
import { createParts } from '@ui-sdk/react/primitive';
import { ChevronDownIcon, SearchIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ClearButton } from '@/components/fields/select-parts';
import { Icon } from '@/components/icon';
import { NameTip, SharedTips } from '@/components/patterns/tip';
import { Button } from '@/components/ui/button';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(iconGrid, { root: 'div', row: 'div', cell: 'div' });

const COLUMNS = 7;
const CELL_SIZE = 40;
const DEBOUNCE_MS = 200;

type Props = FieldProps<IconPicker> & { optionsUrl: string; path: string };

// The icons load as the picker opens. Its rows share the width that a narrow place, or a scrollbar, leaves them.
export function IconPickerField({
    component,
    value,
    onChange,
    onBlur,
    id,
    ariaDescribedBy,
    error,
    disabled,
    optionsUrl,
    path,
}: Props) {
    const { nullable, required, placeholder } = component;
    const t = useTranslator();
    const trigger = useRef<HTMLButtonElement>(null);
    const [open, setOpen] = useState(false);
    const chosen = typeof value === 'string' && value !== '' ? (value as IconName) : null;
    const clearable = nullable && !required && chosen !== null && !disabled;

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div className="relative">
                <Popover open={open} onOpenChange={setOpen}>
                    <PopoverTrigger
                        render={
                            <Button
                                ref={trigger}
                                id={id}
                                type="button"
                                variant="outline"
                                disabled={disabled}
                                onBlur={onBlur}
                                aria-invalid={!!error}
                                aria-describedby={ariaDescribedBy}
                                className={cn(
                                    'h-control w-full justify-between border-input font-normal aria-invalid:border-danger max-md:text-base',
                                    controlState({ disabled }),
                                )}
                            />
                        }
                    >
                        {chosen === null ? (
                            <span className="truncate text-muted-foreground">
                                {placeholder ?? t('forms.fields.icon.pick')}
                            </span>
                        ) : (
                            <span className={cn('flex min-w-0 items-center gap-2', clearable && 'pe-8')}>
                                <Icon name={chosen} missing={null} aria-hidden="true" className="size-4 shrink-0" />
                                <span className="truncate">{iconLabel(chosen)}</span>
                            </span>
                        )}
                        {!disabled && <ChevronDownIcon className="text-muted-foreground" />}
                    </PopoverTrigger>
                    <PopoverContent align="start" className="w-auto max-w-(--available-width) gap-2 p-2">
                        <Picker
                            url={`${optionsUrl}/fields/${encodeURIComponent(path)}/options`}
                            label={component.label}
                            chosen={chosen}
                            onSelect={(icon) => {
                                onChange(icon);
                                setOpen(false);
                            }}
                        />
                    </PopoverContent>
                </Popover>
                {clearable && (
                    <ClearButton
                        aria-label={t('forms.fields.icon.clear')}
                        onClick={() => {
                            onChange(null);
                            trigger.current?.focus();
                        }}
                    />
                )}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

function Picker({
    url,
    label,
    chosen,
    onSelect,
}: {
    url: string;
    label: string;
    chosen: IconName | null;
    onSelect: (icon: string) => void;
}) {
    const t = useTranslator();
    const grid = useRef<HTMLDivElement>(null);
    const [search, setSearch] = useState('');
    const { found, failed, loadMore } = useIcons(url, search.trim());

    return (
        <>
            <InputGroup className="h-control">
                <InputGroupAddon align="inline-start">
                    <SearchIcon aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput
                    type="search"
                    value={search}
                    aria-label={t('forms.fields.icon.search')}
                    placeholder={t('forms.fields.icon.search')}
                    autoComplete="off"
                    spellCheck={false}
                    onChange={(event) => setSearch(event.target.value)}
                    onKeyDown={(event) => {
                        // Enter would submit the form around the field.
                        if (event.key === 'Enter') event.preventDefault();
                        if (event.key !== 'ArrowDown') return;
                        event.preventDefault();
                        grid.current?.querySelector<HTMLElement>('[role=gridcell][tabindex="0"]')?.focus();
                    }}
                />
            </InputGroup>
            {found && found.icons.length > 0 ? (
                <parts.Root
                    // A search starts from the top.
                    key={found.search}
                    ref={grid}
                    count={found.icons.length}
                    columns={COLUMNS}
                    cellSize={CELL_SIZE}
                    onSelect={onSelect}
                    onEnd={loadMore}
                    aria-label={label}
                    className="relative h-60 max-w-full overflow-y-auto overscroll-contain"
                    style={{ width: COLUMNS * CELL_SIZE }}
                >
                    {({ rows, size }) => (
                        <SharedTips>
                            <div role="presentation" style={{ height: size }}>
                                {rows.map(({ index, start }) => (
                                    <parts.Row
                                        key={index}
                                        id={String(index)}
                                        index={index}
                                        start={start}
                                        className="flex w-full"
                                    >
                                        {found.icons.slice(index * COLUMNS, (index + 1) * COLUMNS).map((icon, col) => (
                                            <NameTip
                                                key={icon}
                                                name={iconLabel(icon)}
                                                render={
                                                    <parts.Cell
                                                        id={`${index}:${col}`}
                                                        value={icon}
                                                        row={index}
                                                        col={col}
                                                        selected={icon === chosen}
                                                        style={{ width: `${100 / COLUMNS}%`, height: CELL_SIZE }}
                                                        className="flex cursor-pointer items-center justify-center rounded-md border border-transparent outline-none hover:bg-accent focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:ring-inset aria-selected:bg-accent aria-selected:text-accent-foreground"
                                                    />
                                                }
                                            >
                                                <Icon name={icon} aria-hidden="true" className="size-5" />
                                            </NameTip>
                                        ))}
                                    </parts.Row>
                                ))}
                            </div>
                        </SharedTips>
                    )}
                </parts.Root>
            ) : (
                <p
                    role={failed ? 'alert' : undefined}
                    className="flex h-60 max-w-full items-center justify-center text-sm text-muted-foreground"
                    style={{ width: COLUMNS * CELL_SIZE }}
                >
                    {failed
                        ? t('forms.fields.icon.failed')
                        : found
                          ? t('forms.fields.icon.empty')
                          : t('forms.fields.select.searching')}
                </p>
            )}
        </>
    );
}

type Found = { search: string; icons: IconName[]; page: number; total: number };

// The icons that `search` finds, a page at a time. Those of the last search stay until the next one's come.
function useIcons(url: string, search: string) {
    const t = useTranslator();
    const [found, setFound] = useState<Found>();
    const [failed, setFailed] = useState(false);
    const loading = useRef<AbortController>(undefined);

    const load = (page: number, before: IconName[]) => {
        loading.current?.abort();
        const controller = new AbortController();
        loading.current = controller;
        getJson<IconOptions>(url, { params: search ? { search, page } : { page }, signal: controller.signal })
            .then(({ icons, total }) => {
                // An answer that came as the search changed.
                if (controller.signal.aborted) return;
                setFailed(false);
                setFound({ search, icons: [...before, ...icons], page, total });
                if (page > 1 || !search) return;
                announce(total > 0 ? t('controls.results', { count: total }) : t('controls.no_results'));
            })
            .catch(() => {
                if (controller.signal.aborted || page > 1) return;
                setFound(undefined);
                setFailed(true);
            });
    };

    useEffect(() => {
        loading.current?.abort();
        const timer = setTimeout(() => load(1, []), search ? DEBOUNCE_MS : 0);
        return () => {
            clearTimeout(timer);
            loading.current?.abort();
        };
        // oxlint-disable-next-line react-hooks/exhaustive-deps -- `load` reads these alone
    }, [url, search]);

    const loadMore = () => {
        if (found && found.search === search && found.icons.length < found.total) load(found.page + 1, found.icons);
    };
    return { found, failed, loadMore };
}
