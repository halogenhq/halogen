<?php

declare(strict_types=1);

namespace Halogen\Http\Pages;

use Halogen\Action\Input;
use Halogen\RecordPage;
use Illuminate\Database\Eloquent\Model;

/**
 * A page of a record as what serves the panel's pages takes one.
 *
 * @internal
 */
interface OfRecord
{
    /** @return RecordPage<Model, Input> */
    public function declared(): RecordPage;

    public function withRecord(Model $record): static;

    /** @param Input|null $data What the page shows of its record. */
    public function heading(?Input $data): ?string;
}
