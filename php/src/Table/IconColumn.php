<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Relation;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\Icon;
use Halogen\Schema\IconColumn as Schema;
use Halogen\Support\ShowsIcon;
use Illuminate\Database\Eloquent\Model;

final class IconColumn extends Column
{
    use ShowsIcon;

    /**
     * Shows the icon that `icons()` gives a value, or that the value names, as `graduation-cap` does.
     *
     * @param  ModelColumn<Model, string|int|bool|BackedEnum>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows a yes or a no.
     *
     * @param  ModelColumn<Model, bool>  $column
     */
    public static function boolean(ModelColumn $column): self
    {
        $icon = new self($column);
        $icon->isBoolean = true;

        return $icon;
    }

    /**
     * Shows whether the relation relates any record.
     *
     * @param  Relation<*>  $relation
     */
    public static function exists(Relation $relation): self
    {
        $icon = new self(new Aggregate(AggregateFunction::Exists, $relation));
        $icon->isBoolean = true;

        return $icon;
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), ...$this->iconProperties($this->column));
    }
}
