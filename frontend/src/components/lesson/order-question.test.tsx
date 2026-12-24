import { fireEvent, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";
import { OrderQuestion } from "./order-question";

describe("OrderQuestion", () => {
  it("builds a sentence from cards and lets the learner undo a word", async () => {
    const onChange = vi.fn();
    renderWithI18n(<OrderQuestion tokens={["you", "See", "tomorrow"]} onChange={onChange} locked={false} />);
    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: "See kelimesini ekle" }));
    await user.click(screen.getByRole("button", { name: "you kelimesini ekle" }));
    await user.click(screen.getByRole("button", { name: "tomorrow kelimesini ekle" }));
    expect(onChange).toHaveBeenLastCalledWith("See you tomorrow");
    await user.click(screen.getByRole("button", { name: "you kelimesini kaldır" }));
    expect(onChange).toHaveBeenLastCalledWith("See tomorrow");
    await user.keyboard("{Backspace}");
    expect(onChange).toHaveBeenLastCalledWith("See");
  });

  it("lets the learner type the answer instead, starting from the cards placed so far", async () => {
    localStorage.clear();
    const onChange = vi.fn();
    const user = userEvent.setup();
    renderWithI18n(<OrderQuestion tokens={["you", "See", "tomorrow"]} onChange={onChange} locked={false} />);
    await user.click(screen.getByRole("button", { name: "See kelimesini ekle" }));
    await user.click(screen.getByRole("button", { name: "Yazarak" }));
    const input = screen.getByRole("textbox", { name: "Kurduğun cümle" });
    expect(input).toHaveValue("See");
    await user.type(input, " you tomorrow");
    expect(onChange).toHaveBeenLastCalledWith("See you tomorrow");
    expect(localStorage.getItem("lingo.order.mode")).toBe("typing");
    await user.click(screen.getByRole("button", { name: "Kartlarla" }));
    expect(onChange).toHaveBeenLastCalledWith("See");
  });

  it("drags a card from the bank into the answer and back out", () => {
    const onChange = vi.fn();
    renderWithI18n(<OrderQuestion tokens={["you", "See"]} onChange={onChange} locked={false} />);
    const zone = screen.getByText("Kurduğun cümle").nextElementSibling as HTMLElement;
    zone.getBoundingClientRect = () => ({ left: 0, right: 300, top: 0, bottom: 80, x: 0, y: 0, width: 300, height: 80, toJSON: () => ({}) });
    const card = screen.getByRole("button", { name: "See kelimesini ekle" });
    fireEvent.pointerDown(card, { button: 0, clientX: 100, clientY: 200, pointerId: 1 });
    fireEvent.pointerMove(card, { clientX: 60, clientY: 120, pointerId: 1 });
    fireEvent.pointerMove(card, { clientX: 40, clientY: 40, pointerId: 1 });
    fireEvent.pointerUp(card, { clientX: 40, clientY: 40, pointerId: 1 });
    expect(onChange).toHaveBeenLastCalledWith("See");
    const placed = screen.getByRole("button", { name: "See kelimesini kaldır" });
    fireEvent.pointerDown(placed, { button: 0, clientX: 40, clientY: 40, pointerId: 2 });
    fireEvent.pointerMove(placed, { clientX: 40, clientY: 300, pointerId: 2 });
    fireEvent.pointerUp(placed, { clientX: 40, clientY: 300, pointerId: 2 });
    expect(onChange).toHaveBeenLastCalledWith("");
  });
});
