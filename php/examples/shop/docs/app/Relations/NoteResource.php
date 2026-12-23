<?php

declare(strict_types=1);

namespace Docs\Relations;

use Docs\Models\Note;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Note> */
final class NoteResource extends Resource
{
    protected string $model = Note::class;

    public function recordTitle(Columns $note): Column
    {
        return $note->body;
    }

    public function form(Columns $note): Form
    {
        return Form::make([Textarea::make($note->body)->required()->maxLength(2000)]);
    }

    public function table(Columns $note): Table
    {
        return Table::make([TextColumn::make($note->body)->limit(80)->searchable()]);
    }
}
