<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Term, Term> */
final class TermVariants extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->variants;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name), Textarea::make($columns->summary)->translatable()]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->name)])->recordActions([EditAction::make()]);
    }
}
