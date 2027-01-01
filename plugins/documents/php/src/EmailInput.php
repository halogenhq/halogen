<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\Input;

final readonly class EmailInput implements Input
{
    /** @param string $key One of the document's `keysUsing()`, or an empty text for a document without them. */
    public function __construct(public string $key = '', public string $to = '') {}
}
