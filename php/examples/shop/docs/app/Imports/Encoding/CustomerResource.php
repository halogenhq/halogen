<?php

declare(strict_types=1);

namespace Docs\Imports\Encoding;

use Docs\Imports;
use Halogen\Eloquent\Columns;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

final class CustomerResource extends Imports\CustomerResource
{
    // #region resources/importing/encoding
    public function import(Columns $customer): Importer
    {
        return Importer::make([
            ImportColumn::make($customer->name)->requiredMapping(),
            ImportColumn::make($customer->email)->requiredMapping(),
        ])->csvEncoding('windows-1250');
    }
    // #endregion resources/importing/encoding
}
