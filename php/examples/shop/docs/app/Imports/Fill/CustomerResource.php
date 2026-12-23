<?php

declare(strict_types=1);

namespace Docs\Imports\Fill;

use Docs\Imports;
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

final class CustomerResource extends Imports\CustomerResource
{
    // #region resources/importing/fill
    public function import(Columns $customer): Importer
    {
        return Importer::make([
            ImportColumn::make($customer->name)->requiredMapping(),
            ImportColumn::make($customer->email)->requiredMapping(),
        ])
            ->resolveRecord($customer->email)
            ->fillOnCreate($customer->country, 'Canada');
    }
    // #endregion resources/importing/fill
}
