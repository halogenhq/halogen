<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

use Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException;

/** @internal */
final class InvalidUpdate extends UnprocessableEntityHttpException
{
    public function __construct()
    {
        parent::__construct("The update isn't a Yjs update.");
    }
}
