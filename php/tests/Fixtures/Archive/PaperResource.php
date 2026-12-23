<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/** @extends \Halogen\Resource<Paper> */
class PaperResource extends Resource
{
    /** Ends each save once the record is written. */
    public static bool $fails = false;

    protected string $model = Paper::class;

    public function recordTitle(Columns $paper): Column
    {
        return $paper->title;
    }

    public function form(Columns $paper): Form
    {
        return Form::make([
            TextInput::make($paper->title)->required(),
            FileUpload::make($paper->cover)->disk('local')->directory('covers')->image()->maxSize(100)->storeFileNamesIn($paper->cover_name),
            FileUpload::make($paper->scans)->disk('local')->directory('scans')->acceptedFileTypes('application/pdf', '.txt', 'image/*')->maxFiles(3)
                ->storeFileNamesIn($paper->scan_names)->downloadable()->openable(),
            Hidden::make($paper->scan_names),
            FileUpload::make($paper->poster)->disk('public')->directory('posters')->fileNameUsing(fn (string $name): string => $name)->editableFor('publicize'),
            Select::relationship($paper->binder->name)->createOptionForm()->editOptionForm()->tableSelect(),
        ]);
    }

    public function table(Columns $paper): Table
    {
        return Table::make([
            TextColumn::make($paper->title),
            ImageColumn::make($paper->cover)->alt('Cover')->disk('local'),
            ImageColumn::make($paper->scans)->decorative()->disk('local')->openable()->stacked(),
        ]);
    }

    public function afterSave(Model $record): void
    {
        $this->end();
    }

    public function afterCreate(Model $record): void
    {
        $this->end();
    }

    private function end(): void
    {
        if (self::$fails) {
            throw new RuntimeException('The save ends here.');
        }
    }
}
