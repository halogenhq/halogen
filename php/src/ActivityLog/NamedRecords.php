<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Form\Field;
use Halogen\Http\RelatedItems;
use Halogen\Http\RelatedRecords;
use Halogen\Schema\SelectOption;
use Illuminate\Database\Eloquent\Model;

/**
 * What the user may read of the related records that a page of entries names.
 *
 * @internal
 *
 * @phpstan-import-type Change from ActivityRecorder
 * @phpstan-import-type Beside from RecordTitles
 */
final readonly class NamedRecords
{
    /**
     * @param  array<string, array<string, array<string, string>>>  $titles  By the place of the field, the type and the key.
     * @param  array<string, array<string, array<string, true>>>  $gone  The deleted records whose kept title the user may read.
     * @param  array<string, array<string, true>>  $reached  The items that the user reaches, by the place of their list.
     * @param  array<string, array<string, bool>>  $deleted  The items whose record is gone, and whether the user may read what each held.
     * @param  string|null  $tenant  The tenant of the page.
     */
    public function __construct(private array $titles, private array $gone, private array $reached, private array $deleted, private ?string $tenant) {}

    public static function keyOf(?Model $tenant): ?string
    {
        $key = $tenant?->getKey();

        return is_scalar($key) ? (string) $key : null;
    }

    /** For values that name no related record that the user would read. */
    public static function none(): self
    {
        return new self([], [], [], [], null);
    }

    /**
     * Whether the item of the key shows its values, or its key alone. Null for one that the user doesn't reach.
     *
     * @param  string|null  $tenant  The tenant of the entry, whose records those that are gone were.
     */
    public function showsItem(string $place, mixed $key, ?string $tenant): ?bool
    {
        $key = RelatedItems::text($key);
        if ($key === '') {
            // A proposal's own, which no save has created.
            return true;
        }
        $isReadable = $this->deleted[$place][$key] ?? null;

        return isset($this->reached[$place][$key]) ? true : ($isReadable === null ? null : $isReadable && $tenant === $this->tenant);
    }

    /**
     * The titles of the records that a change shows, by the place of the field that chose them.
     *
     * @param  Change  $change  With the values that the user sees.
     * @param  string|null  $tenant  The tenant of the entry.
     * @param  Beside  $beside  The values beside the field's, before and after the write.
     * @param  string  $prefix  The place of the layout that holds the field.
     * @return array<string, list<SelectOption>>
     */
    public function titles(Field $field, array $change, array $beside, ?string $tenant, string $prefix = ''): array
    {
        $labels = [];
        foreach (RecordTitles::wanted([$field], [$change], isWhole: false, beside: $beside, place: $prefix) as $place => $wanted) {
            foreach ($wanted as $type => ['type' => $parent, 'keys' => $keys]) {
                $kept = array_filter($change['labels'][$place] ?? [], fn (array $option): bool => ($option['parent'] ?? null) === $parent);
                $kept = array_column($kept, 'label', 'value');
                foreach (array_map(strval(...), array_keys($keys)) as $key) {
                    $title = $this->title($place, (string) $type, $key, $kept, $tenant);
                    if ($title !== null) {
                        $labels[$place][] = $parent === null ? new SelectOption($title, $key) : new SelectOption($title, $key, parent: $parent);
                    }
                }
            }
        }

        return $labels;
    }

    /**
     * The titles of the records that a relation manager linked or unlinked.
     *
     * @param  Change  $change
     * @param  string|null  $tenant  The tenant of the entry.
     * @return list<SelectOption>
     */
    public function linked(array $change, ?string $tenant): array
    {
        $place = $change['field'];
        $kept = array_column($change['labels'][$place] ?? [], 'label', 'value');
        $labels = [];
        foreach ([...RelatedRecords::keys($change['old']) ?? [], ...RelatedRecords::keys($change['new']) ?? []] as $key) {
            $title = $this->title($place, '', $key, $kept, $tenant);
            $title === null || $labels[] = new SelectOption($title, $key);
        }

        return $labels;
    }

    /** @param array<array-key, string> $kept The titles that the entry holds, which show for a record that is gone. */
    private function title(string $place, string $type, string $key, array $kept, ?string $tenant): ?string
    {
        $isGone = isset($this->gone[$place][$type][$key]) && $tenant === $this->tenant;

        return $this->titles[$place][$type][$key] ?? ($isGone ? $kept[$key] ?? null : null);
    }
}
