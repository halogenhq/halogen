<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\LinkInput;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Relationship;
use Halogen\Schema\Select as Schema;
use Halogen\Support\Name;

/**
 * The related records that a relation manager's attach or associate picks.
 *
 * @internal
 */
final class RecordsSelect extends Field implements ChoosesRecords
{
    use TakesSeveral;

    public const string NAME = 'records';

    private OfferedRecords $offered;

    private bool $isPreloaded = false;

    public static function of(OfferedRecords $offered, string $label, bool $isPreloaded): self
    {
        $field = new self(new Column(LinkInput::class, self::NAME, isInput: true));
        $field->offered = $offered;
        $field->isPreloaded = $isPreloaded;

        return $field->label((new Name($label))->title())->required();
    }

    public function accepts(): array
    {
        return [ValueKind::Json];
    }

    public function relatedRecords(?string $type = null): OfferedRecords
    {
        return $this->offered;
    }

    public function link(): Link
    {
        return new Link(self::NAME, $this->maxItemsForProcessing);
    }

    public function validationRules(): array
    {
        return $this->listRules();
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            multiple: true,
            relationship: new Relationship($this->offered->title, preload: $this->isPreloaded ?: Absent::Property),
            tableSelect: $this->offered->settings->opensTable ?: Absent::Property,
        );
    }
}
