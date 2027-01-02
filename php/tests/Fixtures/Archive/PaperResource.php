<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Files\FileVisibility;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Halogen\Table\Lens;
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

    public function formLocked(Model $paper): ?string
    {
        return $paper->title === 'Sealed' ? 'It is under seal.' : null;
    }

    public function form(Columns $paper): Form
    {
        return Form::make([
            TextInput::make($paper->title)->required(),
            Section::make('Cover')->schema($this->covers($paper)),
            Tabs::make([
                Tab::make('Files')->schema([
                    FileUpload::make($paper->scans)->disk('local')->directory('scans')->acceptedFileTypes('application/pdf', '.txt', 'image/*')->maxFiles(3)
                        ->storeFileNamesIn($paper->scan_names)->downloadable()->openable(),
                    Hidden::make($paper->scan_names),
                    FileUpload::make($paper->poster)->disk('public')->visibility(FileVisibility::Public)->directory('posters')->fileNameUsing(fn (string $name): string => $name)->editableFor('publicize'),
                ]),
            ]),
            Select::relationship($paper->binder->name)->createOptionForm()->editOptionForm()->tableSelect(),
        ]);
    }

    /**
     * @param  Columns<Paper>  $paper
     * @return list<FileUpload>
     */
    protected function covers(Columns $paper): array
    {
        return [FileUpload::make($paper->cover)->disk('local')->directory('covers')->image()->maxSize(100)->storeFileNamesIn($paper->cover_name)];
    }

    public function table(Columns $paper): Table
    {
        return Table::make([
            TextColumn::make($paper->title),
            ImageColumn::make($paper->cover)->alt('Cover')->disk('local'),
            ImageColumn::make($paper->scans)->decorative()->disk('local')->openable()->stacked(),
        ])->recordActions([Attach::class, EditAction::make(), DeleteAction::make(), ReplicateAction::make()])->expand(Infolist::make([
            ImageEntry::make($paper->cover)->alt('Cover')->disk('local'),
            FileEntry::make($paper->scans)->disk('local'),
        ]));
    }

    public function lenses(Columns $paper): array
    {
        return [Lens::make('shelf')->table(fn (): Table => Table::make([ImageColumn::make($paper->cover)->alt('Cover')->disk('local')]))];
    }

    public function indexHeaderActions(): array
    {
        return [Collect::class];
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
