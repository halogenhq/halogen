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
        Schema::create('meetups', function (Blueprint $table) {
            $table->id();
            $table->string('title');
        });
        Schema::create('talks', function (Blueprint $table) {
            $table->id();
            $table->string('title');
            $table->foreignId('meetup_id')->nullable()->constrained();
        });
        Schema::create('albums', function (Blueprint $table) {
            $table->id();
            $table->string('title');
        });
        Schema::create('publications', function (Blueprint $table) {
            $table->id();
            $table->string('name');
        });
        if (DB::connection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
    }
};
