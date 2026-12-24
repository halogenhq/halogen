<?php

// #region getting-started/tutorial-orders/1
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('orders', function (Blueprint $table) {
            $table->id();
            $table->foreignId('customer_id')->constrained();
            $table->string('number', 20)->unique();
            $table->string('status')->default('pending');
            $table->decimal('total', 10, 2);
            $table->string('shipping_country', 100);
            $table->text('notes')->nullable();
            $table->timestamp('placed_at')->index();
            $table->timestamp('shipped_at')->nullable();
            $table->timestamps();

            $table->index(['status', 'placed_at']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('orders');
    }
};
// #endregion getting-started/tutorial-orders/1
