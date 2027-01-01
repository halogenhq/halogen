<?php

declare(strict_types=1);

// #region test-and-deploy/performance/online-index
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public $withinTransaction = false;

    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table): void {
            $table->index(['user_id', 'placed_at'])->online();
        });
    }
};
// #endregion test-and-deploy/performance/online-index
