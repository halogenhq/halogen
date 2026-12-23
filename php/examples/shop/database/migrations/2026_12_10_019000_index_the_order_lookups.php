<?php

// #region test-and-deploy/doctor/4
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table): void {
            $table->index('user_id');
        });
        Schema::table('categories', function (Blueprint $table): void {
            $table->index('position');
        });
    }
};
// #endregion test-and-deploy/doctor/4
