<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * How a field offers its related records, and what it opens beside them.
 *
 * @internal
 */
final class OptionSettings
{
    public ?Closure $query = null;

    public ?Closure $label = null;

    public ?Closure $description = null;

    public ?Closure $image = null;

    /** @var list<Column<Model, mixed>|RelatedColumn<*, mixed>> */
    public array $searched = [];

    public bool $ignoresRecord = false;

    public bool $createsOption = false;

    public bool $editsOption = false;

    public bool $opensTable = false;

    public ?Closure $createForm = null;

    /** What the user reads of a record that they can't choose. */
    public string $invalidMessage = 'validation.exists';

    /** @var array<string, true> The setters that the host called, which need related records. */
    public array $called = [];

    public function __construct(public int $limit = 50) {}

    /** @return list<self> Those of each model that the field chooses records of. */
    public static function of(object $field): array
    {
        return array_map(fn (OfferedRecords $offered): self => $offered->settings, match (true) {
            $field instanceof MorphKey => array_values($field->types),
            $field instanceof ChoosesRecords => array_filter([$field->relatedRecords()]),
            default => [],
        });
    }

    public function opensModal(): bool
    {
        return $this->createsOption || $this->editsOption || $this->opensTable;
    }
}
