<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\BulkAction;
use Halogen\Action\Input;
use Halogen\Action\Skip;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Model> */
final class PinSelected extends BulkAction
{
    protected string $model = Model::class;

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): void
    {
        if ($record->getAttribute('title') === 'Pinned') {
            throw new Skip('It was pinned.');
        }
        Pin::$pinned[] = class_basename($this->model()).' '.Pin::titleOf($record);
    }
}
