<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\SeriesTag;

/**
 * Every action and form that a HasMany can't have.
 *
 * @extends RelationManager<Issue, Article>
 */
final class Relates extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->articles;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([Select::relationship($columns->author->name)->createOptionForm(), TextInput::make($columns->titel), FileUpload::make($columns->title)->disk('local')]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make((new Columns(SeriesTag::class))->source)])->recordActions([DetachAction::make(), DissociateAction::make(), ReplicateAction::make()]);
    }

    public function headerActions(Columns $columns): array
    {
        return [AttachAction::make()];
    }

    public function joinRowForm(): Form
    {
        return Form::make([TextInput::make((new Columns(SeriesTag::class))->source)]);
    }
}
