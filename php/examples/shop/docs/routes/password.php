<?php

declare(strict_types=1);

// #region users-and-access/password-reset/set-password
use App\Models\User;
use Illuminate\Console\Command;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Hash;

use function Laravel\Prompts\password;

Artisan::command('user:password {email}', function (string $email): void {
    /** @var Command $this */
    $user = User::query()->where('email', $email)->firstOrFail();
    $user->password = Hash::make(password('New password', required: true));
    $user->save();
    $this->info("{$email} may sign in with the new password.");
})->purpose("Set the password of a user who can't sign in");
// #endregion users-and-access/password-reset/set-password
