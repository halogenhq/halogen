<?php

declare(strict_types=1);

use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

const FIREFOX = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:146.0) Gecko/20100101 Firefox/146.0';

/** The table that Laravel's own migration makes. */
function keepsSessions(): void
{
    // The lottery deletes the sessions that expired, in 2 of 100 requests.
    config(['session.driver' => 'database', 'session.lottery' => [0, 100]]);
    // A server keeps the table after its test.
    Schema::dropIfExists('sessions');
    Schema::create('sessions', function (Blueprint $table): void {
        $table->string('id')->primary();
        $table->foreignId('user_id')->nullable()->index();
        $table->string('ip_address', 45)->nullable();
        $table->text('user_agent')->nullable();
        $table->longText('payload');
        $table->integer('last_activity')->index();
    });
}

function leavesSession(string $id, int $user, int $minutesAgo = 0, ?string $agent = FIREFOX): void
{
    DB::table('sessions')->insert(['id' => $id, 'user_id' => $user, 'ip_address' => '192.0.2.10', 'user_agent' => $agent, 'payload' => '', 'last_activity' => now()->subMinutes($minutesAgo)->getTimestamp()]);
}

/** @return list<mixed> */
function sessionsLeft(): array
{
    return array_values(DB::table('sessions')->whereIn('id', ['phone', 'office', 'theirs'])->orderBy('id')->pluck('id')->all());
}
