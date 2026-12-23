<?php

declare(strict_types=1);

namespace App\Listeners;

use App\Jobs\WarnOfGuesses;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Support\Facades\RateLimiter;
use Illuminate\Support\Str;

/** Hears of each login that the website or a panel holds off after too many wrong passwords, and warns once an hour. */
final class WatchForGuesses
{
    public function handle(Lockout $event): void
    {
        $email = $event->request->post('email');
        if (is_string($email)) {
            $email = Str::lower($email);
            // The job looks the address up, so the response takes as long for one that nobody has.
            RateLimiter::attempt("guesses:{$email}", 1, fn () => WarnOfGuesses::dispatch($email, (string) $event->request->ip()), 3600);
        }
    }
}
