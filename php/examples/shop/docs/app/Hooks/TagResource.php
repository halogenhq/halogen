<?php

declare(strict_types=1);

namespace Docs\Hooks;

use App\Models\Tag;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @extends \Halogen\Resource<Tag> */
final class TagResource extends Resource
{
    protected string $model = Tag::class;

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required()->maxLength(255)->unique(),
        ]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([
            TextColumn::make($tag->name)->sortable()->searchable(),
        ]);
    }

    // #region resources/lifecycle-hooks/save
    #[\Override]
    public function saveRecord(Model $tag): void
    {
        if ($tag->isDirty('name')) {
            $tag->slug = Str::slug($tag->name);
        }

        $tag->saveOrFail();
    }
    // #endregion resources/lifecycle-hooks/save
}
