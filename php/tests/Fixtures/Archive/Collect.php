<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\TextInput;

/** @extends ResourceAction<Paper, AttachInput> */
final class Collect extends ResourceAction
{
    protected string $model = Paper::class;

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(AttachInput::class, fn (Columns $input): array => [
            TextInput::make($input->title)->required(),
            FileUpload::make($input->cover)->disk('local')->directory('covers')->image()->required(),
        ]);
    }

    public function handle(Input $input): null
    {
        if ($input->title === 'fail') {
            throw new Fail('The run ends here.');
        }
        Paper::query()->create(['title' => $input->title, 'cover' => $input->cover]);

        return null;
    }
}
