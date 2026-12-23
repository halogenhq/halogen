<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Article> */
class ArticleResource extends Resource
{
    protected string $model = Article::class;

    public function tenantOwnershipRelationship(Columns $article): Relation
    {
        return $article->issue;
    }

    public function recordTitle(Columns $article): Column
    {
        return $article->title;
    }

    public function form(Columns $article): Form
    {
        return Form::make([
            TextInput::make($article->title)->required()->maxLength(120),
            Select::relationship($article->issue->title)->required(),
            Select::relationship($article->author->name)->required(),
        ]);
    }

    public function table(Columns $article): Table
    {
        return Table::make([TextColumn::make($article->title)]);
    }
}
