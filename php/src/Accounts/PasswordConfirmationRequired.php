<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpException;

/** @internal */
final class PasswordConfirmationRequired extends HttpException
{
    public function __construct(public readonly string $returnTo, string $message)
    {
        parent::__construct(Response::HTTP_LOCKED, $message);
    }
}
