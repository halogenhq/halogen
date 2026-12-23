<?php

declare(strict_types=1);

namespace Docs\Plugins\Placement;

// #region extending/build-a-plugin/placement
use App\Models\Tag;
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

    public function __construct(private readonly TagManager $plugin) {}

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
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
        return Table::make([TextColumn::make($tag->name)]);
    }
}
// #endregion extending/build-a-plugin/placement
