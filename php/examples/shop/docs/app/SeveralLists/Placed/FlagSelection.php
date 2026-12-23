<?php

declare(strict_types=1);

namespace Docs\SeveralLists\Placed;

use Docs\SeveralLists\FlagForAdmin;
// #region resources/listing-records/placements
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Model> */
final class FlagSelection extends BulkAction
{
    protected string $model = Model::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->atomic()
            ->successNotificationTitle('Records flagged')
            ->failureNotificationTitle('Could not flag the selection');
    }

    public function handle(Model $record, Input $input): void
    {
        FlagForAdmin::flag($record);
    }
}
// #endregion resources/listing-records/placements
