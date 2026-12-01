void *helper__frame_address_zero() {
    return __builtin_frame_address(0);
}

void *helper__frame_address_three() {
    return __builtin_frame_address(3);
}

void *helper__frame_address_five() {
    return __builtin_frame_address(5);
}