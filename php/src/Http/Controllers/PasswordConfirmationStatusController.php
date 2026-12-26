<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Schema\PasswordConfirmationStatus;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/** @internal */
final readonly class PasswordConfirmationStatusController
{
    public function __invoke(Request $request, PasswordConfirmation $confirmation): JsonResponse
    {
        return new JsonResponse(new PasswordConfirmationStatus($confirmation->isRecent($request)), headers: ['Cache-Control' => 'no-store']);
    }
}
