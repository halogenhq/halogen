<?php

declare(strict_types=1);

namespace Docs\Imports\Limits;

use Docs\Imports;
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

final class CustomerResource extends Imports\CustomerResource
{
    // #region resources/importing/limits
    public function import(Columns $customer): Importer
    {
        return Importer::make([ImportColumn::make($customer->email)->requiredMapping()])
            ->maxBytes(5 * 1024 * 1024)
            ->maxRows(2_000)
            ->chunkSize(50)
            ->fileDisk('imports');
    }
    // #endregion resources/importing/limits
}
