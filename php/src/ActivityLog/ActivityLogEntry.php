<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Attributes\Table;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;

/**
 * Who did what to which record. The keys are text, whatever the models' own are, and outlive what they name.
 *
 * @property string $id
 * @property string|null $user_id
 * @property string $panel
 * @property string|null $resource The slug of the record's resource, or the path of a page.
 * @property string|null $record_key
 * @property string|null $record_title What the resource called the record when the entry was written.
 * @property string $event
 * @property string|null $batch
 * @property string|null $tenant
 * @property array{kind: string, client?: string, token?: string, conversation?: string, impersonator?: string}|null $origin What acted as the user, where it wasn't the user on the panel's own pages.
 * @property list<array{field: string, old: mixed, new: mixed, masked?: true, labels?: array<string, list<array{value: string, label: string, parent?: string}>>}> $changes The labels name the related records of the values.
 * @property string|null $restored_from
 * @property CarbonImmutable $created_at
 */
#[Table('halogen_activity_log')]
class ActivityLogEntry extends Model
{
    use HasUlids;

    public const null UPDATED_AT = null;

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['origin' => 'array', 'changes' => 'array', 'created_at' => 'immutable_datetime'];
    }

    /**
     * Whether the write changed the field.
     *
     * @api
     */
    public function changed(string $field): bool
    {
        // Eloquent keeps what the last save changed in a property of the same name.
        /** @var list<array{field: string}> $changes */
        $changes = $this->getAttribute('changes');

        return array_any($changes, fn (array $change): bool => $change['field'] === $field);
    }
}
