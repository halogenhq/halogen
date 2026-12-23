<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Paper, AttachInput> */
final class Attach extends Action
{
    protected string $model = Paper::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->fillUsing(fn (Paper $paper): AttachInput => new AttachInput($paper->title, $paper->cover))
            ->schema(AttachInput::class, fn (Columns $input): array => [
                TextInput::make($input->title)->nullable(),
                Section::make('Files')->schema([
                    FileUpload::make($input->cover)->disk('local')->directory('covers')->image()->visibleFor('publicize'),
                    FileUpload::make($input->scans)->disk('local')->directory('scans')->acceptedFileTypes('application/pdf')->storeFileNamesIn($input->names),
                ]),
            ]);
    }

    public function handle(Model $record, Input $input): null
    {
        $record->forceFill(['cover' => $input->cover ?? $record->cover, 'scans' => $input->scans, 'scan_names' => $input->names])->save();

        return $input->title === 'fail' ? throw new Fail('The run ends here.') : null;
    }
}
