<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

// The one row that the settings page of the custom pages edits.
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('settings', function (Blueprint $table): void {
            $table->id();
            $table->string('store_name', 100);
            $table->string('support_email');
            $table->decimal('free_shipping_threshold', 10, 2)->nullable();
            $table->text('payment_gateway_key')->nullable();
            $table->timestamps();
        });
        DB::table('settings')->insert(['store_name' => 'Shop', 'support_email' => 'support@example.com', 'free_shipping_threshold' => 100, 'created_at' => now(), 'updated_at' => now()]);
    }
};
