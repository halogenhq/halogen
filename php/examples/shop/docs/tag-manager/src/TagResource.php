<?php

declare(strict_types=1);

namespace Acme\TagManager;

// #region extending/publish-a-plugin/model-of-the-application
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Model&TagModel> */
final class TagResource extends Resource
{
    public function __construct(TagManager $plugin)
    {
        $this->model = $plugin->model;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([TextInput::make($tag->name)->required()->maxLength(255)->unique()]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)->searchable()]);
    }
}
// #endregion extending/publish-a-plugin/model-of-the-application
