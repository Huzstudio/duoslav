import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";
import { ClozeQuestion } from "./cloze-question";
import { MatchQuestion } from "./match-question";
import { OrderQuestion } from "./order-question";

describe("generated practice controls", () => {
  it("matching reports one meaning per line only when every word is paired", async () => {
    const onChange = vi.fn();
    renderWithI18n(<MatchQuestion words={["band", "voice"]} options={["ses", "grup"]} onChange={onChange} locked={false} />);
    await userEvent.selectOptions(screen.getByLabelText("band"), "grup");
    expect(onChange).toHaveBeenLastCalledWith("");
    await userEvent.selectOptions(screen.getByLabelText("voice"), "ses");
    expect(onChange).toHaveBeenLastCalledWith("grup\nses");
  });

  it("matching marks each pair after assessment", () => {
    renderWithI18n(<MatchQuestion words={["band", "voice"]} options={["ses", "grup"]} onChange={vi.fn()} locked results={[true, false]} />);
    expect(screen.getByLabelText("Doğru!")).toBeInTheDocument();
    expect(screen.getByLabelText("Yanlış")).toBeInTheDocument();
    expect(screen.getByLabelText("band")).toBeDisabled();
  });

  it("the word-bank passage fills each gap from the bank", async () => {
    const onChange = vi.fn();
    renderWithI18n(<ClozeQuestion text="Her ___ is Leo. He is a ___." bank={["teacher", "neighbour", "station"]} onChange={onChange} locked={false} />);
    expect(screen.getByText(/Her/)).toHaveAttribute("lang", "en");
    await userEvent.selectOptions(screen.getByLabelText("1. boşluk"), "neighbour");
    await userEvent.selectOptions(screen.getByLabelText("2. boşluk"), "teacher");
    expect(onChange).toHaveBeenLastCalledWith("neighbour\nteacher");
  });

  it("letter tiles build a word without spaces", async () => {
    const onChange = vi.fn();
    renderWithI18n(<OrderQuestion tokens={["n", "a", "b", "d"]} onChange={onChange} locked={false} letters />);
    expect(screen.getByText("Kurduğun kelime")).toBeInTheDocument();
    for (const l of ["b", "a", "n", "d"]) await userEvent.click(screen.getByRole("button", { name: `${l} harfini ekle` }));
    expect(onChange).toHaveBeenLastCalledWith("band");
  });
});
