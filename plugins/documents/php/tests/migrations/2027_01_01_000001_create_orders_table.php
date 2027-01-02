<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('orders', function (Blueprint $table): void {
            $table->id();
            $table->string('number');
            $table->string('customer');
            $table->string('email')->nullable();
            $table->string('locale')->nullable();
        });
        if (DB::connection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
    }
};
