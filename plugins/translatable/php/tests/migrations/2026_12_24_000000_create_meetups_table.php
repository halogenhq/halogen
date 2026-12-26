<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        // What a list's search on PostgreSQL needs.
        if (Schema::getConnection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
        Schema::create('meetups', function (Blueprint $table): void {
            $table->id();
            $table->json('title');
            $table->json('notes')->nullable();
            $table->string('city');
        });
    }
};
