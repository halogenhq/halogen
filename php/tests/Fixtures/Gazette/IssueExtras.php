<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\CheckboxList;
use Halogen\Form\CustomField;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Issue;

/** @extends RelationManager<Issue, Article> */
final class IssueExtras extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->articles;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->title)->required(),
            CustomField::related($columns->input('stickers'), new Stickers, 'StickerPicker'),
            CheckboxList::related($columns->input('slots'), new Slots),
        ]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->title)])->recordActions([EditAction::make()]);
    }
}
