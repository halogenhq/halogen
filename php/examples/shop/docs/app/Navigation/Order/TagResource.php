<?php

declare(strict_types=1);

namespace Docs\Navigation\Order;

use App\Models\Tag;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Tag> */
final class TagResource extends Resource
{
    protected string $model = Tag::class;

    // #region resources/labels-and-urls/hidden
    public function hasNavigation(): bool
    {
        return false;
    }
    // #endregion resources/labels-and-urls/hidden

    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required(),
            TextInput::make($tag->slug)->required(),
        ]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([
            TextColumn::make($tag->name),
        ]);
    }
}
