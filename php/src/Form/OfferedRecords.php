<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * The records of a model that a field or a filter offers.
 *
 * @internal
 */
final readonly class OfferedRecords
{
    /**
     * @param  class-string<Model>  $model
     * @param  string  $key  The model's column whose value the field holds.
     * @param  string  $title  The model's column that labels a record.
     * @param  ?string  $parent  The model's column that holds the key of the record above, in a tree.
     */
    public function __construct(
        public string $model,
        public string $key,
        public string $title,
        public OptionSettings $settings = new OptionSettings,
        public ?string $parent = null,
    ) {}

    /** @param RelatedColumn<*, mixed> $title */
    public static function of(RelatedColumn $title, OptionSettings $settings = new OptionSettings, ?string $parent = null): self
    {
        return new self($title->holder()::class, $title->keyName(), $title->name(), $settings, $parent);
    }

    /** The form that creates a record in place of its resource's own. */
    public function createForm(): ?Form
    {
        $form = $this->settings->createForm === null ? null : ($this->settings->createForm)(new Columns($this->model));

        return $form instanceof Form ? $form : null;
    }
}
