<?php

declare(strict_types=1);

namespace Halogen\Http\Pages;

use Halogen\Action\Input;
use Halogen\Page;
use Halogen\RecordPage;
use Illuminate\Database\Eloquent\Model;

/**
 * @internal
 *
 * @extends Page<Input>
 */
final class ReadRecordPage extends Page implements OfRecord
{
    use HoldsRecord;

    /** @param RecordPage<Model, Input> $declared */
    public function __construct(private readonly RecordPage $declared)
    {
        $this->data = $declared->data();
    }
}
