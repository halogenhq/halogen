<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('posts', function (Blueprint $table): void {
            $table->id();
            $table->string('title');
            $table->string('slug');
            $table->softDeletes();
            $table->timestamps();
        });
        if (DB::connection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
    }
};
