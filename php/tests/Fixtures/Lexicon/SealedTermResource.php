<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<SealedTerm> */
final class SealedTermResource extends Resource
{
    protected string $model = SealedTerm::class;

    public function slug(): string
    {
        return 'terms';
    }

    public function recordTitle(Columns $term): Column
    {
        return $term->name;
    }

    public function form(Columns $term): Form
    {
        return Form::make([TextInput::make($term->name)->required(), Textarea::make($term->summary)->translatable()]);
    }

    public function table(Columns $term): Table
    {
        return Table::make([TextColumn::make($term->name)]);
    }
}
